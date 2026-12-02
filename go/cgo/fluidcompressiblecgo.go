//go:build cgo

package fluidcompressiblecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm
#include "ricemath_fluid_compressible.h"
// Returning a result by value keeps output and detail storage local to each C call.
typedef struct { double value; int32_t code; rm_comp_error_detail detail; const char *names; } rm_go_result64;
typedef struct { float value; int32_t code; rm_comp_error_detail detail; const char *names; } rm_go_result32;
#define RM_WRAP(id, name, type, bits, suffix, params, args, fields) \
 static inline rm_go_result##bits go_##id##suffix params { \
 rm_go_result##bits r = {0}; r.names = fields; \
 r.code = rm_comp_##name##suffix args; return r; }
#define RM_SHAPE0(id,name,a0,a1) \
 RM_WRAP(id,name,double,64,,(double a0, double a1),(a0, a1, &r.value, &r.detail),#a0 " " #a1) \
 RM_WRAP(id,name,float,32,_f32,(float a0, float a1),(a0, a1, &r.value, &r.detail),#a0 " " #a1)
#define RM_SHAPE1(id,name,a0,a1,a2) \
 RM_WRAP(id,name,double,64,,(double a0, double a1, int32_t a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2) \
 RM_WRAP(id,name,float,32,_f32,(float a0, float a1, int32_t a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2)
#define RM_SHAPE2(id,name,a0,a1,a2) \
 RM_WRAP(id,name,double,64,,(double a0, double a1, double a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2) \
 RM_WRAP(id,name,float,32,_f32,(float a0, float a1, float a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2)
#define RM_SHAPE3(id,name,a0) \
 RM_WRAP(id,name,double,64,,(double a0),(a0, &r.value, &r.detail),#a0) \
 RM_WRAP(id,name,float,32,_f32,(float a0),(a0, &r.value, &r.detail),#a0)
#define RM_SHAPE4(id,name,a0,a1,a2,a3) \
 RM_WRAP(id,name,double,64,,(double a0, double a1, double a2, int32_t a3),(a0, a1, a2, a3, &r.value, &r.detail),#a0 " " #a1 " " #a2 " " #a3) \
 RM_WRAP(id,name,float,32,_f32,(float a0, float a1, float a2, int32_t a3),(a0, a1, a2, a3, &r.value, &r.detail),#a0 " " #a1 " " #a2 " " #a3)
RM_SHAPE0(fn0, isentropic_temperature_ratio, gamma, mach) RM_SHAPE0(fn1, isentropic_pressure_ratio, gamma, mach)
RM_SHAPE0(fn2, isentropic_density_ratio, gamma, mach) RM_SHAPE0(fn3, isentropic_area_ratio, gamma, mach)
RM_SHAPE0(fn4, isentropic_mach_from_temperature_ratio, gamma, ratio) RM_SHAPE0(fn5, isentropic_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(fn6, isentropic_mach_from_density_ratio, gamma, ratio) RM_SHAPE1(fn7, isentropic_mach_from_area_ratio, gamma, ratio, regime)
RM_SHAPE0(fn8, normal_shock_mach, gamma, mach) RM_SHAPE0(fn9, normal_shock_pressure_ratio, gamma, mach)
RM_SHAPE0(fn10, normal_shock_density_ratio, gamma, mach) RM_SHAPE0(fn11, normal_shock_temperature_ratio, gamma, mach)
RM_SHAPE0(fn12, normal_shock_total_pressure_ratio, gamma, mach) RM_SHAPE0(fn13, normal_shock_pitot_ratio, gamma, mach)
RM_SHAPE2(fn14, oblique_shock_deflection, gamma, mach, beta) RM_SHAPE2(fn15, oblique_shock_downstream_mach, gamma, mach, beta)
RM_SHAPE0(fn16, oblique_shock_max_deflection, gamma, mach) RM_SHAPE0(fn17, oblique_shock_max_deflection_wave_angle, gamma, mach)
RM_SHAPE0(fn18, oblique_shock_sonic_wave_angle, gamma, mach) RM_SHAPE0(fn19, oblique_shock_sonic_deflection, gamma, mach)
RM_SHAPE0(fn20, prandtl_meyer_angle, gamma, mach) RM_SHAPE3(fn21, prandtl_meyer_max_angle, gamma)
RM_SHAPE0(fn22, prandtl_meyer_mach, gamma, nu) RM_SHAPE2(fn23, expansion_fan_mach, gamma, mach, turn)
RM_SHAPE3(fn24, mach_angle, mach) RM_SHAPE0(fn25, fanno_temperature_ratio, gamma, mach)
RM_SHAPE0(fn26, fanno_pressure_ratio, gamma, mach) RM_SHAPE0(fn27, fanno_density_ratio, gamma, mach)
RM_SHAPE0(fn28, fanno_velocity_ratio, gamma, mach) RM_SHAPE0(fn29, fanno_total_pressure_ratio, gamma, mach)
RM_SHAPE0(fn30, fanno_friction_parameter, gamma, mach) RM_SHAPE0(fn31, rayleigh_pressure_ratio, gamma, mach)
RM_SHAPE0(fn32, rayleigh_temperature_ratio, gamma, mach) RM_SHAPE0(fn33, rayleigh_density_ratio, gamma, mach)
RM_SHAPE0(fn34, rayleigh_velocity_ratio, gamma, mach) RM_SHAPE0(fn35, rayleigh_total_temperature_ratio, gamma, mach)
RM_SHAPE0(fn36, rayleigh_total_pressure_ratio, gamma, mach) RM_SHAPE0(fn37, normal_shock_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(fn38, normal_shock_mach_from_density_ratio, gamma, ratio) RM_SHAPE0(fn39, normal_shock_mach_from_temperature_ratio, gamma, ratio)
RM_SHAPE0(fn40, normal_shock_mach_from_total_pressure_ratio, gamma, ratio) RM_SHAPE0(fn41, normal_shock_mach_from_downstream_mach, gamma, mach2)
RM_SHAPE0(fn42, fanno_mach_from_temperature_ratio, gamma, ratio) RM_SHAPE0(fn43, fanno_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(fn44, rayleigh_mach_from_pressure_ratio, gamma, ratio) RM_SHAPE1(fn45, fanno_mach_from_friction_parameter, gamma, value, regime)
RM_SHAPE1(fn46, fanno_mach_from_total_pressure_ratio, gamma, ratio, regime) RM_SHAPE1(fn47, rayleigh_mach_from_total_temperature_ratio, gamma, ratio, regime)
RM_SHAPE1(fn48, rayleigh_mach_from_total_pressure_ratio, gamma, ratio, regime) RM_SHAPE4(fn49, oblique_shock_wave_angle, gamma, mach, theta, branch)
*/
import "C"

import (
	"fmt"
	"strings"

	fc "github.com/ricemath/ricemath-fluid-compressible-rust/go"
)

type (
	double = C.double
	single = C.float
)

// C scalar aliases keep the precision conversions explicit at each boundary.
type (
	d = C.double
	f = C.float
)

func statusError(code C.int32_t, detail *C.rm_comp_error_detail, names *C.char) error {
	if code == C.RM_COMP_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch code & 255 {
	case C.RM_COMP_INVALID_INPUT:
		name := C.GoString(&detail.field[0])
		position := int(code>>8) - 1
		arguments := strings.Fields(C.GoString(names))
		if position >= 0 && position < len(arguments) {
			name = arguments[position]
		}
		return &fc.InvalidInputError{Name: name, Reason: reason}
	case C.RM_COMP_NO_VALUE:
		return &fc.NoValueError{Reason: reason}
	case C.RM_COMP_NO_CONVERGENCE:
		return &fc.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %s (%d): %s", C.GoString(C.rm_comp_status_name(code)), int32(code), reason)
	}
}

// branchCode avoids truncating a large invalid Go int into a valid C code.
func branchCode(code int) C.int32_t {
	if code != 0 && code != 1 {
		return -1
	}
	return C.int32_t(code)
}

func r64(r C.rm_go_result64) (float64, error) {
	return float64(r.value), statusError(r.code, &r.detail, r.names)
}

func r32(r C.rm_go_result32) (float32, error) {
	return float32(r.value), statusError(r.code, &r.detail, r.names)
}

// IsentropicTemperatureRatio calls the f64 Rust isentropic_temperature_ratio relation through C.
func IsentropicTemperatureRatio(g, m float64) (float64, error) { return r64(C.go_fn0(d(g), d(m))) }

// IsentropicTemperatureRatioF32 calls the f32 Rust isentropic_temperature_ratio relation through C.
func IsentropicTemperatureRatioF32(g, m float32) (float32, error) {
	return r32(C.go_fn0_f32(f(g), f(m)))
}

// IsentropicPressureRatio calls the f64 Rust isentropic_pressure_ratio relation through C.
func IsentropicPressureRatio(g, m float64) (float64, error) { return r64(C.go_fn1(d(g), d(m))) }

// IsentropicPressureRatioF32 calls the f32 Rust isentropic_pressure_ratio relation through C.
func IsentropicPressureRatioF32(g, m float32) (float32, error) { return r32(C.go_fn1_f32(f(g), f(m))) }

// IsentropicDensityRatio calls the f64 Rust isentropic_density_ratio relation through C.
func IsentropicDensityRatio(g, m float64) (float64, error) { return r64(C.go_fn2(d(g), d(m))) }

// IsentropicDensityRatioF32 calls the f32 Rust isentropic_density_ratio relation through C.
func IsentropicDensityRatioF32(g, m float32) (float32, error) { return r32(C.go_fn2_f32(f(g), f(m))) }

// IsentropicAreaRatio calls the f64 Rust isentropic_area_ratio relation through C.
func IsentropicAreaRatio(g, m float64) (float64, error) { return r64(C.go_fn3(d(g), d(m))) }

// IsentropicAreaRatioF32 calls the f32 Rust isentropic_area_ratio relation through C.
func IsentropicAreaRatioF32(g, m float32) (float32, error) { return r32(C.go_fn3_f32(f(g), f(m))) }

// IsentropicMachFromTemperatureRatio calls the f64 Rust isentropic_mach_from_temperature_ratio relation through C.
func IsentropicMachFromTemperatureRatio(g, r float64) (float64, error) {
	return r64(C.go_fn4(d(g), d(r)))
}

// IsentropicMachFromTemperatureRatioF32 calls the f32 Rust isentropic_mach_from_temperature_ratio relation through C.
func IsentropicMachFromTemperatureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn4_f32(f(g), f(r)))
}

// IsentropicMachFromPressureRatio calls the f64 Rust isentropic_mach_from_pressure_ratio relation through C.
func IsentropicMachFromPressureRatio(g, r float64) (float64, error) { return r64(C.go_fn5(d(g), d(r))) }

// IsentropicMachFromPressureRatioF32 calls the f32 Rust isentropic_mach_from_pressure_ratio relation through C.
func IsentropicMachFromPressureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn5_f32(f(g), f(r)))
}

// IsentropicMachFromDensityRatio calls the f64 Rust isentropic_mach_from_density_ratio relation through C.
func IsentropicMachFromDensityRatio(g, r float64) (float64, error) { return r64(C.go_fn6(d(g), d(r))) }

// IsentropicMachFromDensityRatioF32 calls the f32 Rust isentropic_mach_from_density_ratio relation through C.
func IsentropicMachFromDensityRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn6_f32(f(g), f(r)))
}

// IsentropicMachFromAreaRatio calls the f64 Rust isentropic_mach_from_area_ratio relation through C.
func IsentropicMachFromAreaRatio(g, r float64, regime fc.Regime) (float64, error) {
	return r64(C.go_fn7(d(g), d(r), branchCode(int(regime))))
}

// IsentropicMachFromAreaRatioF32 calls the f32 Rust isentropic_mach_from_area_ratio relation through C.
func IsentropicMachFromAreaRatioF32(g, r float32, regime fc.Regime) (float32, error) {
	return r32(C.go_fn7_f32(f(g), f(r), branchCode(int(regime))))
}

// NormalShockMach calls the f64 Rust normal_shock_mach relation through C.
func NormalShockMach(g, m float64) (float64, error) { return r64(C.go_fn8(d(g), d(m))) }

// NormalShockMachF32 calls the f32 Rust normal_shock_mach relation through C.
func NormalShockMachF32(g, m float32) (float32, error) { return r32(C.go_fn8_f32(f(g), f(m))) }

// NormalShockPressureRatio calls the f64 Rust normal_shock_pressure_ratio relation through C.
func NormalShockPressureRatio(g, m float64) (float64, error) { return r64(C.go_fn9(d(g), d(m))) }

// NormalShockPressureRatioF32 calls the f32 Rust normal_shock_pressure_ratio relation through C.
func NormalShockPressureRatioF32(g, m float32) (float32, error) { return r32(C.go_fn9_f32(f(g), f(m))) }

// NormalShockDensityRatio calls the f64 Rust normal_shock_density_ratio relation through C.
func NormalShockDensityRatio(g, m float64) (float64, error) { return r64(C.go_fn10(d(g), d(m))) }

// NormalShockDensityRatioF32 calls the f32 Rust normal_shock_density_ratio relation through C.
func NormalShockDensityRatioF32(g, m float32) (float32, error) { return r32(C.go_fn10_f32(f(g), f(m))) }

// NormalShockTemperatureRatio calls the f64 Rust normal_shock_temperature_ratio relation through C.
func NormalShockTemperatureRatio(g, m float64) (float64, error) { return r64(C.go_fn11(d(g), d(m))) }

// NormalShockTemperatureRatioF32 calls the f32 Rust normal_shock_temperature_ratio relation through C.
func NormalShockTemperatureRatioF32(g, m float32) (float32, error) {
	return r32(C.go_fn11_f32(f(g), f(m)))
}

// NormalShockTotalPressureRatio calls the f64 Rust normal_shock_total_pressure_ratio relation through C.
func NormalShockTotalPressureRatio(g, m float64) (float64, error) { return r64(C.go_fn12(d(g), d(m))) }

// NormalShockTotalPressureRatioF32 calls the f32 Rust normal_shock_total_pressure_ratio relation through C.
func NormalShockTotalPressureRatioF32(g, m float32) (float32, error) {
	return r32(C.go_fn12_f32(f(g), f(m)))
}

// NormalShockPitotRatio calls the f64 Rust normal_shock_pitot_ratio relation through C.
func NormalShockPitotRatio(g, m float64) (float64, error) { return r64(C.go_fn13(d(g), d(m))) }

// NormalShockPitotRatioF32 calls the f32 Rust normal_shock_pitot_ratio relation through C.
func NormalShockPitotRatioF32(g, m float32) (float32, error) { return r32(C.go_fn13_f32(f(g), f(m))) }

// ObliqueShockDeflection calls the f64 Rust oblique_shock_deflection relation through C.
func ObliqueShockDeflection(g, m, b float64) (float64, error) {
	return r64(C.go_fn14(d(g), d(m), d(b)))
}

// ObliqueShockDeflectionF32 calls the f32 Rust oblique_shock_deflection relation through C.
func ObliqueShockDeflectionF32(g, m, b float32) (float32, error) {
	return r32(C.go_fn14_f32(f(g), f(m), f(b)))
}

// ObliqueShockDownstreamMach calls the f64 Rust oblique_shock_downstream_mach relation through C.
func ObliqueShockDownstreamMach(g, m, b float64) (float64, error) {
	return r64(C.go_fn15(d(g), d(m), d(b)))
}

// ObliqueShockDownstreamMachF32 calls the f32 Rust oblique_shock_downstream_mach relation through C.
func ObliqueShockDownstreamMachF32(g, m, b float32) (float32, error) {
	return r32(C.go_fn15_f32(f(g), f(m), f(b)))
}

// ObliqueShockMaxDeflection calls the f64 Rust oblique_shock_max_deflection relation through C.
func ObliqueShockMaxDeflection(g, m float64) (float64, error) { return r64(C.go_fn16(d(g), d(m))) }

// ObliqueShockMaxDeflectionF32 calls the f32 Rust oblique_shock_max_deflection relation through C.
func ObliqueShockMaxDeflectionF32(g, m float32) (float32, error) {
	return r32(C.go_fn16_f32(f(g), f(m)))
}

// ObliqueShockMaxDeflectionWaveAngle calls the f64 Rust oblique_shock_max_deflection_wave_angle relation through C.
func ObliqueShockMaxDeflectionWaveAngle(g, m float64) (float64, error) {
	return r64(C.go_fn17(d(g), d(m)))
}

// ObliqueShockMaxDeflectionWaveAngleF32 calls the f32 Rust oblique_shock_max_deflection_wave_angle relation through C.
func ObliqueShockMaxDeflectionWaveAngleF32(g, m float32) (float32, error) {
	return r32(C.go_fn17_f32(f(g), f(m)))
}

// ObliqueShockSonicWaveAngle calls the f64 Rust oblique_shock_sonic_wave_angle relation through C.
func ObliqueShockSonicWaveAngle(g, m float64) (float64, error) { return r64(C.go_fn18(d(g), d(m))) }

// ObliqueShockSonicWaveAngleF32 calls the f32 Rust oblique_shock_sonic_wave_angle relation through C.
func ObliqueShockSonicWaveAngleF32(g, m float32) (float32, error) {
	return r32(C.go_fn18_f32(f(g), f(m)))
}

// ObliqueShockSonicDeflection calls the f64 Rust oblique_shock_sonic_deflection relation through C.
func ObliqueShockSonicDeflection(g, m float64) (float64, error) { return r64(C.go_fn19(d(g), d(m))) }

// ObliqueShockSonicDeflectionF32 calls the f32 Rust oblique_shock_sonic_deflection relation through C.
func ObliqueShockSonicDeflectionF32(g, m float32) (float32, error) {
	return r32(C.go_fn19_f32(f(g), f(m)))
}

// PrandtlMeyerAngle calls the f64 Rust prandtl_meyer_angle relation through C.
func PrandtlMeyerAngle(g, m float64) (float64, error) { return r64(C.go_fn20(d(g), d(m))) }

// PrandtlMeyerAngleF32 calls the f32 Rust prandtl_meyer_angle relation through C.
func PrandtlMeyerAngleF32(g, m float32) (float32, error) { return r32(C.go_fn20_f32(f(g), f(m))) }

// PrandtlMeyerMaxAngle calls the f64 Rust prandtl_meyer_max_angle relation through C.
func PrandtlMeyerMaxAngle(g float64) (float64, error) { return r64(C.go_fn21(d(g))) }

// PrandtlMeyerMaxAngleF32 calls the f32 Rust prandtl_meyer_max_angle relation through C.
func PrandtlMeyerMaxAngleF32(g float32) (float32, error) { return r32(C.go_fn21_f32(f(g))) }

// PrandtlMeyerMach calls the f64 Rust prandtl_meyer_mach relation through C.
func PrandtlMeyerMach(g, n float64) (float64, error) { return r64(C.go_fn22(d(g), d(n))) }

// PrandtlMeyerMachF32 calls the f32 Rust prandtl_meyer_mach relation through C.
func PrandtlMeyerMachF32(g, n float32) (float32, error) { return r32(C.go_fn22_f32(f(g), f(n))) }

// ExpansionFanMach calls the f64 Rust expansion_fan_mach relation through C.
func ExpansionFanMach(g, m, t float64) (float64, error) { return r64(C.go_fn23(d(g), d(m), d(t))) }

// ExpansionFanMachF32 calls the f32 Rust expansion_fan_mach relation through C.
func ExpansionFanMachF32(g, m, t float32) (float32, error) {
	return r32(C.go_fn23_f32(f(g), f(m), f(t)))
}

// MachAngle calls the f64 Rust mach_angle relation through C.
func MachAngle(m float64) (float64, error) { return r64(C.go_fn24(d(m))) }

// MachAngleF32 calls the f32 Rust mach_angle relation through C.
func MachAngleF32(m float32) (float32, error) { return r32(C.go_fn24_f32(f(m))) }

// FannoTemperatureRatio calls the f64 Rust fanno_temperature_ratio relation through C.
func FannoTemperatureRatio(g, m float64) (float64, error) { return r64(C.go_fn25(d(g), d(m))) }

// FannoTemperatureRatioF32 calls the f32 Rust fanno_temperature_ratio relation through C.
func FannoTemperatureRatioF32(g, m float32) (float32, error) { return r32(C.go_fn25_f32(f(g), f(m))) }

// FannoPressureRatio calls the f64 Rust fanno_pressure_ratio relation through C.
func FannoPressureRatio(g, m float64) (float64, error) { return r64(C.go_fn26(d(g), d(m))) }

// FannoPressureRatioF32 calls the f32 Rust fanno_pressure_ratio relation through C.
func FannoPressureRatioF32(g, m float32) (float32, error) { return r32(C.go_fn26_f32(f(g), f(m))) }

// FannoDensityRatio calls the f64 Rust fanno_density_ratio relation through C.
func FannoDensityRatio(g, m float64) (float64, error) { return r64(C.go_fn27(d(g), d(m))) }

// FannoDensityRatioF32 calls the f32 Rust fanno_density_ratio relation through C.
func FannoDensityRatioF32(g, m float32) (float32, error) { return r32(C.go_fn27_f32(f(g), f(m))) }

// FannoVelocityRatio calls the f64 Rust fanno_velocity_ratio relation through C.
func FannoVelocityRatio(g, m float64) (float64, error) { return r64(C.go_fn28(d(g), d(m))) }

// FannoVelocityRatioF32 calls the f32 Rust fanno_velocity_ratio relation through C.
func FannoVelocityRatioF32(g, m float32) (float32, error) { return r32(C.go_fn28_f32(f(g), f(m))) }

// FannoTotalPressureRatio calls the f64 Rust fanno_total_pressure_ratio relation through C.
func FannoTotalPressureRatio(g, m float64) (float64, error) { return r64(C.go_fn29(d(g), d(m))) }

// FannoTotalPressureRatioF32 calls the f32 Rust fanno_total_pressure_ratio relation through C.
func FannoTotalPressureRatioF32(g, m float32) (float32, error) { return r32(C.go_fn29_f32(f(g), f(m))) }

// FannoFrictionParameter calls the f64 Rust fanno_friction_parameter relation through C.
func FannoFrictionParameter(g, m float64) (float64, error) { return r64(C.go_fn30(d(g), d(m))) }

// FannoFrictionParameterF32 calls the f32 Rust fanno_friction_parameter relation through C.
func FannoFrictionParameterF32(g, m float32) (float32, error) { return r32(C.go_fn30_f32(f(g), f(m))) }

// RayleighPressureRatio calls the f64 Rust rayleigh_pressure_ratio relation through C.
func RayleighPressureRatio(g, m float64) (float64, error) { return r64(C.go_fn31(d(g), d(m))) }

// RayleighPressureRatioF32 calls the f32 Rust rayleigh_pressure_ratio relation through C.
func RayleighPressureRatioF32(g, m float32) (float32, error) { return r32(C.go_fn31_f32(f(g), f(m))) }

// RayleighTemperatureRatio calls the f64 Rust rayleigh_temperature_ratio relation through C.
func RayleighTemperatureRatio(g, m float64) (float64, error) { return r64(C.go_fn32(d(g), d(m))) }

// RayleighTemperatureRatioF32 calls the f32 Rust rayleigh_temperature_ratio relation through C.
func RayleighTemperatureRatioF32(g, m float32) (float32, error) {
	return r32(C.go_fn32_f32(f(g), f(m)))
}

// RayleighDensityRatio calls the f64 Rust rayleigh_density_ratio relation through C.
func RayleighDensityRatio(g, m float64) (float64, error) { return r64(C.go_fn33(d(g), d(m))) }

// RayleighDensityRatioF32 calls the f32 Rust rayleigh_density_ratio relation through C.
func RayleighDensityRatioF32(g, m float32) (float32, error) { return r32(C.go_fn33_f32(f(g), f(m))) }

// RayleighVelocityRatio calls the f64 Rust rayleigh_velocity_ratio relation through C.
func RayleighVelocityRatio(g, m float64) (float64, error) { return r64(C.go_fn34(d(g), d(m))) }

// RayleighVelocityRatioF32 calls the f32 Rust rayleigh_velocity_ratio relation through C.
func RayleighVelocityRatioF32(g, m float32) (float32, error) { return r32(C.go_fn34_f32(f(g), f(m))) }

// RayleighTotalTemperatureRatio calls the f64 Rust rayleigh_total_temperature_ratio relation through C.
func RayleighTotalTemperatureRatio(g, m float64) (float64, error) { return r64(C.go_fn35(d(g), d(m))) }

// RayleighTotalTemperatureRatioF32 calls the f32 Rust rayleigh_total_temperature_ratio relation through C.
func RayleighTotalTemperatureRatioF32(g, m float32) (float32, error) {
	return r32(C.go_fn35_f32(f(g), f(m)))
}

// RayleighTotalPressureRatio calls the f64 Rust rayleigh_total_pressure_ratio relation through C.
func RayleighTotalPressureRatio(g, m float64) (float64, error) { return r64(C.go_fn36(d(g), d(m))) }

// RayleighTotalPressureRatioF32 calls the f32 Rust rayleigh_total_pressure_ratio relation through C.
func RayleighTotalPressureRatioF32(g, m float32) (float32, error) {
	return r32(C.go_fn36_f32(f(g), f(m)))
}

// NormalShockMachFromPressureRatio calls the f64 Rust normal_shock_mach_from_pressure_ratio relation through C.
func NormalShockMachFromPressureRatio(g, r float64) (float64, error) {
	return r64(C.go_fn37(d(g), d(r)))
}

// NormalShockMachFromPressureRatioF32 calls the f32 Rust normal_shock_mach_from_pressure_ratio relation through C.
func NormalShockMachFromPressureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn37_f32(f(g), f(r)))
}

// NormalShockMachFromDensityRatio calls the f64 Rust normal_shock_mach_from_density_ratio relation through C.
func NormalShockMachFromDensityRatio(g, r float64) (float64, error) {
	return r64(C.go_fn38(d(g), d(r)))
}

// NormalShockMachFromDensityRatioF32 calls the f32 Rust normal_shock_mach_from_density_ratio relation through C.
func NormalShockMachFromDensityRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn38_f32(f(g), f(r)))
}

// NormalShockMachFromTemperatureRatio calls the f64 Rust normal_shock_mach_from_temperature_ratio relation through C.
func NormalShockMachFromTemperatureRatio(g, r float64) (float64, error) {
	return r64(C.go_fn39(d(g), d(r)))
}

// NormalShockMachFromTemperatureRatioF32 calls the f32 Rust normal_shock_mach_from_temperature_ratio relation through C.
func NormalShockMachFromTemperatureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn39_f32(f(g), f(r)))
}

// NormalShockMachFromTotalPressureRatio calls the f64 Rust normal_shock_mach_from_total_pressure_ratio relation through C.
func NormalShockMachFromTotalPressureRatio(g, r float64) (float64, error) {
	return r64(C.go_fn40(d(g), d(r)))
}

// NormalShockMachFromTotalPressureRatioF32 calls the f32 Rust normal_shock_mach_from_total_pressure_ratio relation through C.
func NormalShockMachFromTotalPressureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn40_f32(f(g), f(r)))
}

// NormalShockMachFromDownstreamMach calls the f64 Rust normal_shock_mach_from_downstream_mach relation through C.
func NormalShockMachFromDownstreamMach(g float64, m2 float64) (float64, error) {
	return r64(C.go_fn41(d(g), d(m2)))
}

// NormalShockMachFromDownstreamMachF32 calls the f32 Rust normal_shock_mach_from_downstream_mach relation through C.
func NormalShockMachFromDownstreamMachF32(g float32, m2 float32) (float32, error) {
	return r32(C.go_fn41_f32(f(g), f(m2)))
}

// FannoMachFromTemperatureRatio calls the f64 Rust fanno_mach_from_temperature_ratio relation through C.
func FannoMachFromTemperatureRatio(g, r float64) (float64, error) { return r64(C.go_fn42(d(g), d(r))) }

// FannoMachFromTemperatureRatioF32 calls the f32 Rust fanno_mach_from_temperature_ratio relation through C.
func FannoMachFromTemperatureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn42_f32(f(g), f(r)))
}

// FannoMachFromPressureRatio calls the f64 Rust fanno_mach_from_pressure_ratio relation through C.
func FannoMachFromPressureRatio(g, r float64) (float64, error) { return r64(C.go_fn43(d(g), d(r))) }

// FannoMachFromPressureRatioF32 calls the f32 Rust fanno_mach_from_pressure_ratio relation through C.
func FannoMachFromPressureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn43_f32(f(g), f(r)))
}

// RayleighMachFromPressureRatio calls the f64 Rust rayleigh_mach_from_pressure_ratio relation through C.
func RayleighMachFromPressureRatio(g, r float64) (float64, error) { return r64(C.go_fn44(d(g), d(r))) }

// RayleighMachFromPressureRatioF32 calls the f32 Rust rayleigh_mach_from_pressure_ratio relation through C.
func RayleighMachFromPressureRatioF32(g, r float32) (float32, error) {
	return r32(C.go_fn44_f32(f(g), f(r)))
}

// FannoMachFromFrictionParameter calls the f64 Rust fanno_mach_from_friction_parameter relation through C.
func FannoMachFromFrictionParameter(g, v float64, regime fc.Regime) (float64, error) {
	return r64(C.go_fn45(d(g), d(v), branchCode(int(regime))))
}

// FannoMachFromFrictionParameterF32 calls the f32 Rust fanno_mach_from_friction_parameter relation through C.
func FannoMachFromFrictionParameterF32(g, v float32, regime fc.Regime) (float32, error) {
	return r32(C.go_fn45_f32(f(g), f(v), branchCode(int(regime))))
}

// FannoMachFromTotalPressureRatio calls the f64 Rust fanno_mach_from_total_pressure_ratio relation through C.
func FannoMachFromTotalPressureRatio(g, r float64, regime fc.Regime) (float64, error) {
	return r64(C.go_fn46(d(g), d(r), branchCode(int(regime))))
}

// FannoMachFromTotalPressureRatioF32 calls the f32 Rust fanno_mach_from_total_pressure_ratio relation through C.
func FannoMachFromTotalPressureRatioF32(g, r float32, regime fc.Regime) (float32, error) {
	return r32(C.go_fn46_f32(f(g), f(r), branchCode(int(regime))))
}

// RayleighMachFromTotalTemperatureRatio calls the f64 Rust rayleigh_mach_from_total_temperature_ratio relation through C.
func RayleighMachFromTotalTemperatureRatio(g, r float64, regime fc.Regime) (float64, error) {
	return r64(C.go_fn47(d(g), d(r), branchCode(int(regime))))
}

// RayleighMachFromTotalTemperatureRatioF32 calls the f32 Rust rayleigh_mach_from_total_temperature_ratio relation through C.
func RayleighMachFromTotalTemperatureRatioF32(g, r float32, regime fc.Regime) (float32, error) {
	return r32(C.go_fn47_f32(f(g), f(r), branchCode(int(regime))))
}

// RayleighMachFromTotalPressureRatio calls the f64 Rust rayleigh_mach_from_total_pressure_ratio relation through C.
func RayleighMachFromTotalPressureRatio(g, r float64, regime fc.Regime) (float64, error) {
	return r64(C.go_fn48(d(g), d(r), branchCode(int(regime))))
}

// RayleighMachFromTotalPressureRatioF32 calls the f32 Rust rayleigh_mach_from_total_pressure_ratio relation through C.
func RayleighMachFromTotalPressureRatioF32(g, r float32, regime fc.Regime) (float32, error) {
	return r32(C.go_fn48_f32(f(g), f(r), branchCode(int(regime))))
}

// ObliqueShockWaveAngle calls the f64 Rust oblique_shock_wave_angle relation through C.
func ObliqueShockWaveAngle(g, m, t float64, branch fc.ShockBranch) (float64, error) {
	return r64(C.go_fn49(d(g), d(m), d(t), branchCode(int(branch))))
}

// ObliqueShockWaveAngleF32 calls the f32 Rust oblique_shock_wave_angle relation through C.
func ObliqueShockWaveAngleF32(g, m, t float32, branch fc.ShockBranch) (float32, error) {
	return r32(C.go_fn49_f32(f(g), f(m), f(t), branchCode(int(branch))))
}

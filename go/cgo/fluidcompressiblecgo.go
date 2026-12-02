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
RM_SHAPE0(fn0, isentropic_temperature_ratio, gamma, mach)
RM_SHAPE0(fn1, isentropic_pressure_ratio, gamma, mach)
RM_SHAPE0(fn2, isentropic_density_ratio, gamma, mach)
RM_SHAPE0(fn3, isentropic_area_ratio, gamma, mach)
RM_SHAPE0(fn4, isentropic_mach_from_temperature_ratio, gamma, ratio)
RM_SHAPE0(fn5, isentropic_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(fn6, isentropic_mach_from_density_ratio, gamma, ratio)
RM_SHAPE1(fn7, isentropic_mach_from_area_ratio, gamma, ratio, regime)
RM_SHAPE0(fn8, normal_shock_mach, gamma, mach)
RM_SHAPE0(fn9, normal_shock_pressure_ratio, gamma, mach)
RM_SHAPE0(fn10, normal_shock_density_ratio, gamma, mach)
RM_SHAPE0(fn11, normal_shock_temperature_ratio, gamma, mach)
RM_SHAPE0(fn12, normal_shock_total_pressure_ratio, gamma, mach)
RM_SHAPE0(fn13, normal_shock_pitot_ratio, gamma, mach)
RM_SHAPE2(fn14, oblique_shock_deflection, gamma, mach, beta)
RM_SHAPE2(fn15, oblique_shock_downstream_mach, gamma, mach, beta)
RM_SHAPE0(fn16, oblique_shock_max_deflection, gamma, mach)
RM_SHAPE0(fn17, oblique_shock_max_deflection_wave_angle, gamma, mach)
RM_SHAPE0(fn18, oblique_shock_sonic_wave_angle, gamma, mach)
RM_SHAPE0(fn19, oblique_shock_sonic_deflection, gamma, mach)
RM_SHAPE0(fn20, prandtl_meyer_angle, gamma, mach)
RM_SHAPE3(fn21, prandtl_meyer_max_angle, gamma)
RM_SHAPE0(fn22, prandtl_meyer_mach, gamma, nu)
RM_SHAPE2(fn23, expansion_fan_mach, gamma, mach, turn)
RM_SHAPE3(fn24, mach_angle, mach)
RM_SHAPE0(fn25, fanno_temperature_ratio, gamma, mach)
RM_SHAPE0(fn26, fanno_pressure_ratio, gamma, mach)
RM_SHAPE0(fn27, fanno_density_ratio, gamma, mach)
RM_SHAPE0(fn28, fanno_velocity_ratio, gamma, mach)
RM_SHAPE0(fn29, fanno_total_pressure_ratio, gamma, mach)
RM_SHAPE0(fn30, fanno_friction_parameter, gamma, mach)
RM_SHAPE0(fn31, rayleigh_pressure_ratio, gamma, mach)
RM_SHAPE0(fn32, rayleigh_temperature_ratio, gamma, mach)
RM_SHAPE0(fn33, rayleigh_density_ratio, gamma, mach)
RM_SHAPE0(fn34, rayleigh_velocity_ratio, gamma, mach)
RM_SHAPE0(fn35, rayleigh_total_temperature_ratio, gamma, mach)
RM_SHAPE0(fn36, rayleigh_total_pressure_ratio, gamma, mach)
RM_SHAPE0(fn37, normal_shock_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(fn38, normal_shock_mach_from_density_ratio, gamma, ratio)
RM_SHAPE0(fn39, normal_shock_mach_from_temperature_ratio, gamma, ratio)
RM_SHAPE0(fn40, normal_shock_mach_from_total_pressure_ratio, gamma, ratio)
RM_SHAPE0(fn41, normal_shock_mach_from_downstream_mach, gamma, mach2)
RM_SHAPE0(fn42, fanno_mach_from_temperature_ratio, gamma, ratio)
RM_SHAPE0(fn43, fanno_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(fn44, rayleigh_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE1(fn45, fanno_mach_from_friction_parameter, gamma, value, regime)
RM_SHAPE1(fn46, fanno_mach_from_total_pressure_ratio, gamma, ratio, regime)
RM_SHAPE1(fn47, rayleigh_mach_from_total_temperature_ratio, gamma, ratio, regime)
RM_SHAPE1(fn48, rayleigh_mach_from_total_pressure_ratio, gamma, ratio, regime)
RM_SHAPE4(fn49, oblique_shock_wave_angle, gamma, mach, theta, branch)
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

func result64(r C.rm_go_result64) (float64, error) {
	return float64(r.value), statusError(r.code, &r.detail, r.names)
}

func result32(r C.rm_go_result32) (float32, error) {
	return float32(r.value), statusError(r.code, &r.detail, r.names)
}

// IsentropicTemperatureRatio calls the f64 Rust isentropic_temperature_ratio relation through C.
func IsentropicTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn0(double(gamma), double(mach)))
}

// IsentropicTemperatureRatioF32 calls the f32 Rust isentropic_temperature_ratio relation through C.
func IsentropicTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn0_f32(single(gamma), single(mach)))
}

// IsentropicPressureRatio calls the f64 Rust isentropic_pressure_ratio relation through C.
func IsentropicPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn1(double(gamma), double(mach)))
}

// IsentropicPressureRatioF32 calls the f32 Rust isentropic_pressure_ratio relation through C.
func IsentropicPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn1_f32(single(gamma), single(mach)))
}

// IsentropicDensityRatio calls the f64 Rust isentropic_density_ratio relation through C.
func IsentropicDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn2(double(gamma), double(mach)))
}

// IsentropicDensityRatioF32 calls the f32 Rust isentropic_density_ratio relation through C.
func IsentropicDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn2_f32(single(gamma), single(mach)))
}

// IsentropicAreaRatio calls the f64 Rust isentropic_area_ratio relation through C.
func IsentropicAreaRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn3(double(gamma), double(mach)))
}

// IsentropicAreaRatioF32 calls the f32 Rust isentropic_area_ratio relation through C.
func IsentropicAreaRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn3_f32(single(gamma), single(mach)))
}

// IsentropicMachFromTemperatureRatio calls the f64 Rust isentropic_mach_from_temperature_ratio relation through C.
func IsentropicMachFromTemperatureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn4(double(gamma), double(ratio)))
}

// IsentropicMachFromTemperatureRatioF32 calls the f32 Rust isentropic_mach_from_temperature_ratio relation through C.
func IsentropicMachFromTemperatureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn4_f32(single(gamma), single(ratio)))
}

// IsentropicMachFromPressureRatio calls the f64 Rust isentropic_mach_from_pressure_ratio relation through C.
func IsentropicMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn5(double(gamma), double(ratio)))
}

// IsentropicMachFromPressureRatioF32 calls the f32 Rust isentropic_mach_from_pressure_ratio relation through C.
func IsentropicMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn5_f32(single(gamma), single(ratio)))
}

// IsentropicMachFromDensityRatio calls the f64 Rust isentropic_mach_from_density_ratio relation through C.
func IsentropicMachFromDensityRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn6(double(gamma), double(ratio)))
}

// IsentropicMachFromDensityRatioF32 calls the f32 Rust isentropic_mach_from_density_ratio relation through C.
func IsentropicMachFromDensityRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn6_f32(single(gamma), single(ratio)))
}

// IsentropicMachFromAreaRatio calls the f64 Rust isentropic_mach_from_area_ratio relation through C.
func IsentropicMachFromAreaRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_fn7(double(gamma), double(ratio), branchCode(int(regime))))
}

// IsentropicMachFromAreaRatioF32 calls the f32 Rust isentropic_mach_from_area_ratio relation through C.
func IsentropicMachFromAreaRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_fn7_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

// NormalShockMach calls the f64 Rust normal_shock_mach relation through C.
func NormalShockMach(gamma, mach float64) (float64, error) {
	return result64(C.go_fn8(double(gamma), double(mach)))
}

// NormalShockMachF32 calls the f32 Rust normal_shock_mach relation through C.
func NormalShockMachF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn8_f32(single(gamma), single(mach)))
}

// NormalShockPressureRatio calls the f64 Rust normal_shock_pressure_ratio relation through C.
func NormalShockPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn9(double(gamma), double(mach)))
}

// NormalShockPressureRatioF32 calls the f32 Rust normal_shock_pressure_ratio relation through C.
func NormalShockPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn9_f32(single(gamma), single(mach)))
}

// NormalShockDensityRatio calls the f64 Rust normal_shock_density_ratio relation through C.
func NormalShockDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn10(double(gamma), double(mach)))
}

// NormalShockDensityRatioF32 calls the f32 Rust normal_shock_density_ratio relation through C.
func NormalShockDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn10_f32(single(gamma), single(mach)))
}

// NormalShockTemperatureRatio calls the f64 Rust normal_shock_temperature_ratio relation through C.
func NormalShockTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn11(double(gamma), double(mach)))
}

// NormalShockTemperatureRatioF32 calls the f32 Rust normal_shock_temperature_ratio relation through C.
func NormalShockTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn11_f32(single(gamma), single(mach)))
}

// NormalShockTotalPressureRatio calls the f64 Rust normal_shock_total_pressure_ratio relation through C.
func NormalShockTotalPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn12(double(gamma), double(mach)))
}

// NormalShockTotalPressureRatioF32 calls the f32 Rust normal_shock_total_pressure_ratio relation through C.
func NormalShockTotalPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn12_f32(single(gamma), single(mach)))
}

// NormalShockPitotRatio calls the f64 Rust normal_shock_pitot_ratio relation through C.
func NormalShockPitotRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn13(double(gamma), double(mach)))
}

// NormalShockPitotRatioF32 calls the f32 Rust normal_shock_pitot_ratio relation through C.
func NormalShockPitotRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn13_f32(single(gamma), single(mach)))
}

// ObliqueShockDeflection calls the f64 Rust oblique_shock_deflection relation through C.
func ObliqueShockDeflection(gamma, mach, beta float64) (float64, error) {
	return result64(C.go_fn14(double(gamma), double(mach), double(beta)))
}

// ObliqueShockDeflectionF32 calls the f32 Rust oblique_shock_deflection relation through C.
func ObliqueShockDeflectionF32(gamma, mach, beta float32) (float32, error) {
	return result32(C.go_fn14_f32(single(gamma), single(mach), single(beta)))
}

// ObliqueShockDownstreamMach calls the f64 Rust oblique_shock_downstream_mach relation through C.
func ObliqueShockDownstreamMach(gamma, mach, beta float64) (float64, error) {
	return result64(C.go_fn15(double(gamma), double(mach), double(beta)))
}

// ObliqueShockDownstreamMachF32 calls the f32 Rust oblique_shock_downstream_mach relation through C.
func ObliqueShockDownstreamMachF32(gamma, mach, beta float32) (float32, error) {
	return result32(C.go_fn15_f32(single(gamma), single(mach), single(beta)))
}

// ObliqueShockMaxDeflection calls the f64 Rust oblique_shock_max_deflection relation through C.
func ObliqueShockMaxDeflection(gamma, mach float64) (float64, error) {
	return result64(C.go_fn16(double(gamma), double(mach)))
}

// ObliqueShockMaxDeflectionF32 calls the f32 Rust oblique_shock_max_deflection relation through C.
func ObliqueShockMaxDeflectionF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn16_f32(single(gamma), single(mach)))
}

// ObliqueShockMaxDeflectionWaveAngle calls the f64 Rust oblique_shock_max_deflection_wave_angle relation through C.
func ObliqueShockMaxDeflectionWaveAngle(gamma, mach float64) (float64, error) {
	return result64(C.go_fn17(double(gamma), double(mach)))
}

// ObliqueShockMaxDeflectionWaveAngleF32 calls the f32 Rust oblique_shock_max_deflection_wave_angle relation through C.
func ObliqueShockMaxDeflectionWaveAngleF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn17_f32(single(gamma), single(mach)))
}

// ObliqueShockSonicWaveAngle calls the f64 Rust oblique_shock_sonic_wave_angle relation through C.
func ObliqueShockSonicWaveAngle(gamma, mach float64) (float64, error) {
	return result64(C.go_fn18(double(gamma), double(mach)))
}

// ObliqueShockSonicWaveAngleF32 calls the f32 Rust oblique_shock_sonic_wave_angle relation through C.
func ObliqueShockSonicWaveAngleF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn18_f32(single(gamma), single(mach)))
}

// ObliqueShockSonicDeflection calls the f64 Rust oblique_shock_sonic_deflection relation through C.
func ObliqueShockSonicDeflection(gamma, mach float64) (float64, error) {
	return result64(C.go_fn19(double(gamma), double(mach)))
}

// ObliqueShockSonicDeflectionF32 calls the f32 Rust oblique_shock_sonic_deflection relation through C.
func ObliqueShockSonicDeflectionF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn19_f32(single(gamma), single(mach)))
}

// PrandtlMeyerAngle calls the f64 Rust prandtl_meyer_angle relation through C.
func PrandtlMeyerAngle(gamma, mach float64) (float64, error) {
	return result64(C.go_fn20(double(gamma), double(mach)))
}

// PrandtlMeyerAngleF32 calls the f32 Rust prandtl_meyer_angle relation through C.
func PrandtlMeyerAngleF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn20_f32(single(gamma), single(mach)))
}

// PrandtlMeyerMaxAngle calls the f64 Rust prandtl_meyer_max_angle relation through C.
func PrandtlMeyerMaxAngle(gamma float64) (float64, error) { return result64(C.go_fn21(double(gamma))) }

// PrandtlMeyerMaxAngleF32 calls the f32 Rust prandtl_meyer_max_angle relation through C.
func PrandtlMeyerMaxAngleF32(gamma float32) (float32, error) {
	return result32(C.go_fn21_f32(single(gamma)))
}

// PrandtlMeyerMach calls the f64 Rust prandtl_meyer_mach relation through C.
func PrandtlMeyerMach(gamma, nu float64) (float64, error) {
	return result64(C.go_fn22(double(gamma), double(nu)))
}

// PrandtlMeyerMachF32 calls the f32 Rust prandtl_meyer_mach relation through C.
func PrandtlMeyerMachF32(gamma, nu float32) (float32, error) {
	return result32(C.go_fn22_f32(single(gamma), single(nu)))
}

// ExpansionFanMach calls the f64 Rust expansion_fan_mach relation through C.
func ExpansionFanMach(gamma, mach, turn float64) (float64, error) {
	return result64(C.go_fn23(double(gamma), double(mach), double(turn)))
}

// ExpansionFanMachF32 calls the f32 Rust expansion_fan_mach relation through C.
func ExpansionFanMachF32(gamma, mach, turn float32) (float32, error) {
	return result32(C.go_fn23_f32(single(gamma), single(mach), single(turn)))
}

// MachAngle calls the f64 Rust mach_angle relation through C.
func MachAngle(mach float64) (float64, error) { return result64(C.go_fn24(double(mach))) }

// MachAngleF32 calls the f32 Rust mach_angle relation through C.
func MachAngleF32(mach float32) (float32, error) { return result32(C.go_fn24_f32(single(mach))) }

// FannoTemperatureRatio calls the f64 Rust fanno_temperature_ratio relation through C.
func FannoTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn25(double(gamma), double(mach)))
}

// FannoTemperatureRatioF32 calls the f32 Rust fanno_temperature_ratio relation through C.
func FannoTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn25_f32(single(gamma), single(mach)))
}

// FannoPressureRatio calls the f64 Rust fanno_pressure_ratio relation through C.
func FannoPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn26(double(gamma), double(mach)))
}

// FannoPressureRatioF32 calls the f32 Rust fanno_pressure_ratio relation through C.
func FannoPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn26_f32(single(gamma), single(mach)))
}

// FannoDensityRatio calls the f64 Rust fanno_density_ratio relation through C.
func FannoDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn27(double(gamma), double(mach)))
}

// FannoDensityRatioF32 calls the f32 Rust fanno_density_ratio relation through C.
func FannoDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn27_f32(single(gamma), single(mach)))
}

// FannoVelocityRatio calls the f64 Rust fanno_velocity_ratio relation through C.
func FannoVelocityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn28(double(gamma), double(mach)))
}

// FannoVelocityRatioF32 calls the f32 Rust fanno_velocity_ratio relation through C.
func FannoVelocityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn28_f32(single(gamma), single(mach)))
}

// FannoTotalPressureRatio calls the f64 Rust fanno_total_pressure_ratio relation through C.
func FannoTotalPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn29(double(gamma), double(mach)))
}

// FannoTotalPressureRatioF32 calls the f32 Rust fanno_total_pressure_ratio relation through C.
func FannoTotalPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn29_f32(single(gamma), single(mach)))
}

// FannoFrictionParameter calls the f64 Rust fanno_friction_parameter relation through C.
func FannoFrictionParameter(gamma, mach float64) (float64, error) {
	return result64(C.go_fn30(double(gamma), double(mach)))
}

// FannoFrictionParameterF32 calls the f32 Rust fanno_friction_parameter relation through C.
func FannoFrictionParameterF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn30_f32(single(gamma), single(mach)))
}

// RayleighPressureRatio calls the f64 Rust rayleigh_pressure_ratio relation through C.
func RayleighPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn31(double(gamma), double(mach)))
}

// RayleighPressureRatioF32 calls the f32 Rust rayleigh_pressure_ratio relation through C.
func RayleighPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn31_f32(single(gamma), single(mach)))
}

// RayleighTemperatureRatio calls the f64 Rust rayleigh_temperature_ratio relation through C.
func RayleighTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn32(double(gamma), double(mach)))
}

// RayleighTemperatureRatioF32 calls the f32 Rust rayleigh_temperature_ratio relation through C.
func RayleighTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn32_f32(single(gamma), single(mach)))
}

// RayleighDensityRatio calls the f64 Rust rayleigh_density_ratio relation through C.
func RayleighDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn33(double(gamma), double(mach)))
}

// RayleighDensityRatioF32 calls the f32 Rust rayleigh_density_ratio relation through C.
func RayleighDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn33_f32(single(gamma), single(mach)))
}

// RayleighVelocityRatio calls the f64 Rust rayleigh_velocity_ratio relation through C.
func RayleighVelocityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn34(double(gamma), double(mach)))
}

// RayleighVelocityRatioF32 calls the f32 Rust rayleigh_velocity_ratio relation through C.
func RayleighVelocityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn34_f32(single(gamma), single(mach)))
}

// RayleighTotalTemperatureRatio calls the f64 Rust rayleigh_total_temperature_ratio relation through C.
func RayleighTotalTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn35(double(gamma), double(mach)))
}

// RayleighTotalTemperatureRatioF32 calls the f32 Rust rayleigh_total_temperature_ratio relation through C.
func RayleighTotalTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn35_f32(single(gamma), single(mach)))
}

// RayleighTotalPressureRatio calls the f64 Rust rayleigh_total_pressure_ratio relation through C.
func RayleighTotalPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fn36(double(gamma), double(mach)))
}

// RayleighTotalPressureRatioF32 calls the f32 Rust rayleigh_total_pressure_ratio relation through C.
func RayleighTotalPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fn36_f32(single(gamma), single(mach)))
}

// NormalShockMachFromPressureRatio calls the f64 Rust normal_shock_mach_from_pressure_ratio relation through C.
func NormalShockMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn37(double(gamma), double(ratio)))
}

// NormalShockMachFromPressureRatioF32 calls the f32 Rust normal_shock_mach_from_pressure_ratio relation through C.
func NormalShockMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn37_f32(single(gamma), single(ratio)))
}

// NormalShockMachFromDensityRatio calls the f64 Rust normal_shock_mach_from_density_ratio relation through C.
func NormalShockMachFromDensityRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn38(double(gamma), double(ratio)))
}

// NormalShockMachFromDensityRatioF32 calls the f32 Rust normal_shock_mach_from_density_ratio relation through C.
func NormalShockMachFromDensityRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn38_f32(single(gamma), single(ratio)))
}

// NormalShockMachFromTemperatureRatio calls the f64 Rust normal_shock_mach_from_temperature_ratio relation through C.
func NormalShockMachFromTemperatureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn39(double(gamma), double(ratio)))
}

// NormalShockMachFromTemperatureRatioF32 calls the f32 Rust normal_shock_mach_from_temperature_ratio relation through C.
func NormalShockMachFromTemperatureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn39_f32(single(gamma), single(ratio)))
}

// NormalShockMachFromTotalPressureRatio calls the f64 Rust normal_shock_mach_from_total_pressure_ratio relation through C.
func NormalShockMachFromTotalPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn40(double(gamma), double(ratio)))
}

// NormalShockMachFromTotalPressureRatioF32 calls the f32 Rust normal_shock_mach_from_total_pressure_ratio relation through C.
func NormalShockMachFromTotalPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn40_f32(single(gamma), single(ratio)))
}

// NormalShockMachFromDownstreamMach calls the f64 Rust normal_shock_mach_from_downstream_mach relation through C.
func NormalShockMachFromDownstreamMach(gamma float64, mach2 float64) (float64, error) {
	return result64(C.go_fn41(double(gamma), double(mach2)))
}

// NormalShockMachFromDownstreamMachF32 calls the f32 Rust normal_shock_mach_from_downstream_mach relation through C.
func NormalShockMachFromDownstreamMachF32(gamma float32, mach2 float32) (float32, error) {
	return result32(C.go_fn41_f32(single(gamma), single(mach2)))
}

// FannoMachFromTemperatureRatio calls the f64 Rust fanno_mach_from_temperature_ratio relation through C.
func FannoMachFromTemperatureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn42(double(gamma), double(ratio)))
}

// FannoMachFromTemperatureRatioF32 calls the f32 Rust fanno_mach_from_temperature_ratio relation through C.
func FannoMachFromTemperatureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn42_f32(single(gamma), single(ratio)))
}

// FannoMachFromPressureRatio calls the f64 Rust fanno_mach_from_pressure_ratio relation through C.
func FannoMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn43(double(gamma), double(ratio)))
}

// FannoMachFromPressureRatioF32 calls the f32 Rust fanno_mach_from_pressure_ratio relation through C.
func FannoMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn43_f32(single(gamma), single(ratio)))
}

// RayleighMachFromPressureRatio calls the f64 Rust rayleigh_mach_from_pressure_ratio relation through C.
func RayleighMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fn44(double(gamma), double(ratio)))
}

// RayleighMachFromPressureRatioF32 calls the f32 Rust rayleigh_mach_from_pressure_ratio relation through C.
func RayleighMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fn44_f32(single(gamma), single(ratio)))
}

// FannoMachFromFrictionParameter calls the f64 Rust fanno_mach_from_friction_parameter relation through C.
func FannoMachFromFrictionParameter(gamma, value float64, regime fc.Regime) (float64, error) {
	return result64(C.go_fn45(double(gamma), double(value), branchCode(int(regime))))
}

// FannoMachFromFrictionParameterF32 calls the f32 Rust fanno_mach_from_friction_parameter relation through C.
func FannoMachFromFrictionParameterF32(gamma, value float32, regime fc.Regime) (float32, error) {
	return result32(C.go_fn45_f32(single(gamma), single(value), branchCode(int(regime))))
}

// FannoMachFromTotalPressureRatio calls the f64 Rust fanno_mach_from_total_pressure_ratio relation through C.
func FannoMachFromTotalPressureRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_fn46(double(gamma), double(ratio), branchCode(int(regime))))
}

// FannoMachFromTotalPressureRatioF32 calls the f32 Rust fanno_mach_from_total_pressure_ratio relation through C.
func FannoMachFromTotalPressureRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_fn46_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

// RayleighMachFromTotalTemperatureRatio calls the f64 Rust rayleigh_mach_from_total_temperature_ratio relation through C.
func RayleighMachFromTotalTemperatureRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_fn47(double(gamma), double(ratio), branchCode(int(regime))))
}

// RayleighMachFromTotalTemperatureRatioF32 calls the f32 Rust rayleigh_mach_from_total_temperature_ratio relation through C.
func RayleighMachFromTotalTemperatureRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_fn47_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

// RayleighMachFromTotalPressureRatio calls the f64 Rust rayleigh_mach_from_total_pressure_ratio relation through C.
func RayleighMachFromTotalPressureRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_fn48(double(gamma), double(ratio), branchCode(int(regime))))
}

// RayleighMachFromTotalPressureRatioF32 calls the f32 Rust rayleigh_mach_from_total_pressure_ratio relation through C.
func RayleighMachFromTotalPressureRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_fn48_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

// ObliqueShockWaveAngle calls the f64 Rust oblique_shock_wave_angle relation through C.
func ObliqueShockWaveAngle(gamma, mach, theta float64, branch fc.ShockBranch) (float64, error) {
	return result64(C.go_fn49(double(gamma), double(mach), double(theta), branchCode(int(branch))))
}

// ObliqueShockWaveAngleF32 calls the f32 Rust oblique_shock_wave_angle relation through C.
func ObliqueShockWaveAngleF32(gamma, mach, theta float32, branch fc.ShockBranch) (float32, error) {
	return result32(C.go_fn49_f32(single(gamma), single(mach), single(theta), branchCode(int(branch))))
}

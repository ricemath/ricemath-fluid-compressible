//go:build cgo

package fluidcompressiblecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_compressible_capi.a -ldl -lpthread -lm
#include "ricemath_fluid_compressible.h"
// Returning a result by value keeps output and detail storage local to each C call.
typedef struct { double value; int32_t code; rm_comp_error_detail detail; const char *names; } rm_go_result64;
typedef struct { float value; int32_t code; rm_comp_error_detail detail; const char *names; } rm_go_result32;
#define RM_WRAP(name, type, bits, suffix, params, args, fields) \
 static inline rm_go_result##bits go_##name##suffix params { \
 rm_go_result##bits r = {0}; r.names = fields; \
 r.code = rm_comp_##name##suffix args; return r; }
#define RM_SHAPE0(name,a0,a1) \
 RM_WRAP(name,double,64,,(double a0, double a1),(a0, a1, &r.value, &r.detail),#a0 " " #a1) \
 RM_WRAP(name,float,32,_f32,(float a0, float a1),(a0, a1, &r.value, &r.detail),#a0 " " #a1)
#define RM_SHAPE1(name,a0,a1,a2) \
 RM_WRAP(name,double,64,,(double a0, double a1, int32_t a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2) \
 RM_WRAP(name,float,32,_f32,(float a0, float a1, int32_t a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2)
#define RM_SHAPE2(name,a0,a1,a2) \
 RM_WRAP(name,double,64,,(double a0, double a1, double a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2) \
 RM_WRAP(name,float,32,_f32,(float a0, float a1, float a2),(a0, a1, a2, &r.value, &r.detail),#a0 " " #a1 " " #a2)
#define RM_SHAPE3(name,a0) \
 RM_WRAP(name,double,64,,(double a0),(a0, &r.value, &r.detail),#a0) \
 RM_WRAP(name,float,32,_f32,(float a0),(a0, &r.value, &r.detail),#a0)
#define RM_SHAPE4(name,a0,a1,a2,a3) \
 RM_WRAP(name,double,64,,(double a0, double a1, double a2, int32_t a3),(a0, a1, a2, a3, &r.value, &r.detail),#a0 " " #a1 " " #a2 " " #a3) \
 RM_WRAP(name,float,32,_f32,(float a0, float a1, float a2, int32_t a3),(a0, a1, a2, a3, &r.value, &r.detail),#a0 " " #a1 " " #a2 " " #a3)
RM_SHAPE0(isentropic_temperature_ratio, gamma, mach)
RM_SHAPE0(isentropic_pressure_ratio, gamma, mach)
RM_SHAPE0(isentropic_density_ratio, gamma, mach)
RM_SHAPE0(isentropic_area_ratio, gamma, mach)
RM_SHAPE0(isentropic_mach_from_temperature_ratio, gamma, ratio)
RM_SHAPE0(isentropic_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(isentropic_mach_from_density_ratio, gamma, ratio)
RM_SHAPE1(isentropic_mach_from_area_ratio, gamma, ratio, regime)
RM_SHAPE0(normal_shock_mach, gamma, mach)
RM_SHAPE0(normal_shock_pressure_ratio, gamma, mach)
RM_SHAPE0(normal_shock_density_ratio, gamma, mach)
RM_SHAPE0(normal_shock_temperature_ratio, gamma, mach)
RM_SHAPE0(normal_shock_total_pressure_ratio, gamma, mach)
RM_SHAPE0(normal_shock_pitot_ratio, gamma, mach)
RM_SHAPE2(oblique_shock_deflection, gamma, mach, beta)
RM_SHAPE2(oblique_shock_downstream_mach, gamma, mach, beta)
RM_SHAPE0(oblique_shock_max_deflection, gamma, mach)
RM_SHAPE0(oblique_shock_max_deflection_wave_angle, gamma, mach)
RM_SHAPE0(oblique_shock_sonic_wave_angle, gamma, mach)
RM_SHAPE0(oblique_shock_sonic_deflection, gamma, mach)
RM_SHAPE0(prandtl_meyer_angle, gamma, mach)
RM_SHAPE3(prandtl_meyer_max_angle, gamma)
RM_SHAPE0(prandtl_meyer_mach, gamma, nu)
RM_SHAPE2(expansion_fan_mach, gamma, mach, turn)
RM_SHAPE3(mach_angle, mach)
RM_SHAPE0(fanno_temperature_ratio, gamma, mach)
RM_SHAPE0(fanno_pressure_ratio, gamma, mach)
RM_SHAPE0(fanno_density_ratio, gamma, mach)
RM_SHAPE0(fanno_velocity_ratio, gamma, mach)
RM_SHAPE0(fanno_total_pressure_ratio, gamma, mach)
RM_SHAPE0(fanno_friction_parameter, gamma, mach)
RM_SHAPE0(rayleigh_pressure_ratio, gamma, mach)
RM_SHAPE0(rayleigh_temperature_ratio, gamma, mach)
RM_SHAPE0(rayleigh_density_ratio, gamma, mach)
RM_SHAPE0(rayleigh_velocity_ratio, gamma, mach)
RM_SHAPE0(rayleigh_total_temperature_ratio, gamma, mach)
RM_SHAPE0(rayleigh_total_pressure_ratio, gamma, mach)
RM_SHAPE0(normal_shock_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(normal_shock_mach_from_density_ratio, gamma, ratio)
RM_SHAPE0(normal_shock_mach_from_temperature_ratio, gamma, ratio)
RM_SHAPE0(normal_shock_mach_from_total_pressure_ratio, gamma, ratio)
RM_SHAPE0(normal_shock_mach_from_downstream_mach, gamma, mach2)
RM_SHAPE0(fanno_mach_from_temperature_ratio, gamma, ratio)
RM_SHAPE0(fanno_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE0(rayleigh_mach_from_pressure_ratio, gamma, ratio)
RM_SHAPE1(fanno_mach_from_friction_parameter, gamma, value, regime)
RM_SHAPE1(fanno_mach_from_total_pressure_ratio, gamma, ratio, regime)
RM_SHAPE1(rayleigh_mach_from_total_temperature_ratio, gamma, ratio, regime)
RM_SHAPE1(rayleigh_mach_from_total_pressure_ratio, gamma, ratio, regime)
RM_SHAPE4(oblique_shock_wave_angle, gamma, mach, theta, branch)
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

func IsentropicTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_isentropic_temperature_ratio(double(gamma), double(mach)))
}

func IsentropicTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_isentropic_temperature_ratio_f32(single(gamma), single(mach)))
}

func IsentropicPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_isentropic_pressure_ratio(double(gamma), double(mach)))
}

func IsentropicPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_isentropic_pressure_ratio_f32(single(gamma), single(mach)))
}

func IsentropicDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_isentropic_density_ratio(double(gamma), double(mach)))
}

func IsentropicDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_isentropic_density_ratio_f32(single(gamma), single(mach)))
}

func IsentropicAreaRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_isentropic_area_ratio(double(gamma), double(mach)))
}

func IsentropicAreaRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_isentropic_area_ratio_f32(single(gamma), single(mach)))
}

func IsentropicMachFromTemperatureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_isentropic_mach_from_temperature_ratio(double(gamma), double(ratio)))
}

func IsentropicMachFromTemperatureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_isentropic_mach_from_temperature_ratio_f32(single(gamma), single(ratio)))
}

func IsentropicMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_isentropic_mach_from_pressure_ratio(double(gamma), double(ratio)))
}

func IsentropicMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_isentropic_mach_from_pressure_ratio_f32(single(gamma), single(ratio)))
}

func IsentropicMachFromDensityRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_isentropic_mach_from_density_ratio(double(gamma), double(ratio)))
}

func IsentropicMachFromDensityRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_isentropic_mach_from_density_ratio_f32(single(gamma), single(ratio)))
}

func IsentropicMachFromAreaRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_isentropic_mach_from_area_ratio(double(gamma), double(ratio), branchCode(int(regime))))
}

func IsentropicMachFromAreaRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_isentropic_mach_from_area_ratio_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

func NormalShockMach(gamma, mach float64) (float64, error) {
	return result64(C.go_normal_shock_mach(double(gamma), double(mach)))
}

func NormalShockMachF32(gamma, mach float32) (float32, error) {
	return result32(C.go_normal_shock_mach_f32(single(gamma), single(mach)))
}

func NormalShockPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_normal_shock_pressure_ratio(double(gamma), double(mach)))
}

func NormalShockPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_normal_shock_pressure_ratio_f32(single(gamma), single(mach)))
}

func NormalShockDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_normal_shock_density_ratio(double(gamma), double(mach)))
}

func NormalShockDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_normal_shock_density_ratio_f32(single(gamma), single(mach)))
}

func NormalShockTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_normal_shock_temperature_ratio(double(gamma), double(mach)))
}

func NormalShockTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_normal_shock_temperature_ratio_f32(single(gamma), single(mach)))
}

func NormalShockTotalPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_normal_shock_total_pressure_ratio(double(gamma), double(mach)))
}

func NormalShockTotalPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_normal_shock_total_pressure_ratio_f32(single(gamma), single(mach)))
}

func NormalShockPitotRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_normal_shock_pitot_ratio(double(gamma), double(mach)))
}

func NormalShockPitotRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_normal_shock_pitot_ratio_f32(single(gamma), single(mach)))
}

func ObliqueShockDeflection(gamma, mach, beta float64) (float64, error) {
	return result64(C.go_oblique_shock_deflection(double(gamma), double(mach), double(beta)))
}

func ObliqueShockDeflectionF32(gamma, mach, beta float32) (float32, error) {
	return result32(C.go_oblique_shock_deflection_f32(single(gamma), single(mach), single(beta)))
}

func ObliqueShockDownstreamMach(gamma, mach, beta float64) (float64, error) {
	return result64(C.go_oblique_shock_downstream_mach(double(gamma), double(mach), double(beta)))
}

func ObliqueShockDownstreamMachF32(gamma, mach, beta float32) (float32, error) {
	return result32(C.go_oblique_shock_downstream_mach_f32(single(gamma), single(mach), single(beta)))
}

func ObliqueShockMaxDeflection(gamma, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_max_deflection(double(gamma), double(mach)))
}

func ObliqueShockMaxDeflectionF32(gamma, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_max_deflection_f32(single(gamma), single(mach)))
}

func ObliqueShockMaxDeflectionWaveAngle(gamma, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_max_deflection_wave_angle(double(gamma), double(mach)))
}

func ObliqueShockMaxDeflectionWaveAngleF32(gamma, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_max_deflection_wave_angle_f32(single(gamma), single(mach)))
}

func ObliqueShockSonicWaveAngle(gamma, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_sonic_wave_angle(double(gamma), double(mach)))
}

func ObliqueShockSonicWaveAngleF32(gamma, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_sonic_wave_angle_f32(single(gamma), single(mach)))
}

func ObliqueShockSonicDeflection(gamma, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_sonic_deflection(double(gamma), double(mach)))
}

func ObliqueShockSonicDeflectionF32(gamma, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_sonic_deflection_f32(single(gamma), single(mach)))
}

func PrandtlMeyerAngle(gamma, mach float64) (float64, error) {
	return result64(C.go_prandtl_meyer_angle(double(gamma), double(mach)))
}

func PrandtlMeyerAngleF32(gamma, mach float32) (float32, error) {
	return result32(C.go_prandtl_meyer_angle_f32(single(gamma), single(mach)))
}

func PrandtlMeyerMaxAngle(gamma float64) (float64, error) {
	return result64(C.go_prandtl_meyer_max_angle(double(gamma)))
}

func PrandtlMeyerMaxAngleF32(gamma float32) (float32, error) {
	return result32(C.go_prandtl_meyer_max_angle_f32(single(gamma)))
}

func PrandtlMeyerMach(gamma, nu float64) (float64, error) {
	return result64(C.go_prandtl_meyer_mach(double(gamma), double(nu)))
}

func PrandtlMeyerMachF32(gamma, nu float32) (float32, error) {
	return result32(C.go_prandtl_meyer_mach_f32(single(gamma), single(nu)))
}

func ExpansionFanMach(gamma, mach, turn float64) (float64, error) {
	return result64(C.go_expansion_fan_mach(double(gamma), double(mach), double(turn)))
}

func ExpansionFanMachF32(gamma, mach, turn float32) (float32, error) {
	return result32(C.go_expansion_fan_mach_f32(single(gamma), single(mach), single(turn)))
}

func MachAngle(mach float64) (float64, error) { return result64(C.go_mach_angle(double(mach))) }

func MachAngleF32(mach float32) (float32, error) { return result32(C.go_mach_angle_f32(single(mach))) }

func FannoTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fanno_temperature_ratio(double(gamma), double(mach)))
}

func FannoTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fanno_temperature_ratio_f32(single(gamma), single(mach)))
}

func FannoPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fanno_pressure_ratio(double(gamma), double(mach)))
}

func FannoPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fanno_pressure_ratio_f32(single(gamma), single(mach)))
}

func FannoDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fanno_density_ratio(double(gamma), double(mach)))
}

func FannoDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fanno_density_ratio_f32(single(gamma), single(mach)))
}

func FannoVelocityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fanno_velocity_ratio(double(gamma), double(mach)))
}

func FannoVelocityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fanno_velocity_ratio_f32(single(gamma), single(mach)))
}

func FannoTotalPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_fanno_total_pressure_ratio(double(gamma), double(mach)))
}

func FannoTotalPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fanno_total_pressure_ratio_f32(single(gamma), single(mach)))
}

func FannoFrictionParameter(gamma, mach float64) (float64, error) {
	return result64(C.go_fanno_friction_parameter(double(gamma), double(mach)))
}

func FannoFrictionParameterF32(gamma, mach float32) (float32, error) {
	return result32(C.go_fanno_friction_parameter_f32(single(gamma), single(mach)))
}

func RayleighPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_rayleigh_pressure_ratio(double(gamma), double(mach)))
}

func RayleighPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_rayleigh_pressure_ratio_f32(single(gamma), single(mach)))
}

func RayleighTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_rayleigh_temperature_ratio(double(gamma), double(mach)))
}

func RayleighTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_rayleigh_temperature_ratio_f32(single(gamma), single(mach)))
}

func RayleighDensityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_rayleigh_density_ratio(double(gamma), double(mach)))
}

func RayleighDensityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_rayleigh_density_ratio_f32(single(gamma), single(mach)))
}

func RayleighVelocityRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_rayleigh_velocity_ratio(double(gamma), double(mach)))
}

func RayleighVelocityRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_rayleigh_velocity_ratio_f32(single(gamma), single(mach)))
}

func RayleighTotalTemperatureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_rayleigh_total_temperature_ratio(double(gamma), double(mach)))
}

func RayleighTotalTemperatureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_rayleigh_total_temperature_ratio_f32(single(gamma), single(mach)))
}

func RayleighTotalPressureRatio(gamma, mach float64) (float64, error) {
	return result64(C.go_rayleigh_total_pressure_ratio(double(gamma), double(mach)))
}

func RayleighTotalPressureRatioF32(gamma, mach float32) (float32, error) {
	return result32(C.go_rayleigh_total_pressure_ratio_f32(single(gamma), single(mach)))
}

func NormalShockMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_pressure_ratio(double(gamma), double(ratio)))
}

func NormalShockMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_pressure_ratio_f32(single(gamma), single(ratio)))
}

func NormalShockMachFromDensityRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_density_ratio(double(gamma), double(ratio)))
}

func NormalShockMachFromDensityRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_density_ratio_f32(single(gamma), single(ratio)))
}

func NormalShockMachFromTemperatureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_temperature_ratio(double(gamma), double(ratio)))
}

func NormalShockMachFromTemperatureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_temperature_ratio_f32(single(gamma), single(ratio)))
}

func NormalShockMachFromTotalPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_total_pressure_ratio(double(gamma), double(ratio)))
}

func NormalShockMachFromTotalPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_total_pressure_ratio_f32(single(gamma), single(ratio)))
}

func NormalShockMachFromDownstreamMach(gamma float64, mach2 float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_downstream_mach(double(gamma), double(mach2)))
}

func NormalShockMachFromDownstreamMachF32(gamma float32, mach2 float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_downstream_mach_f32(single(gamma), single(mach2)))
}

func FannoMachFromTemperatureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fanno_mach_from_temperature_ratio(double(gamma), double(ratio)))
}

func FannoMachFromTemperatureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fanno_mach_from_temperature_ratio_f32(single(gamma), single(ratio)))
}

func FannoMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_fanno_mach_from_pressure_ratio(double(gamma), double(ratio)))
}

func FannoMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_fanno_mach_from_pressure_ratio_f32(single(gamma), single(ratio)))
}

func RayleighMachFromPressureRatio(gamma, ratio float64) (float64, error) {
	return result64(C.go_rayleigh_mach_from_pressure_ratio(double(gamma), double(ratio)))
}

func RayleighMachFromPressureRatioF32(gamma, ratio float32) (float32, error) {
	return result32(C.go_rayleigh_mach_from_pressure_ratio_f32(single(gamma), single(ratio)))
}

func FannoMachFromFrictionParameter(gamma, value float64, regime fc.Regime) (float64, error) {
	return result64(C.go_fanno_mach_from_friction_parameter(double(gamma), double(value), branchCode(int(regime))))
}

func FannoMachFromFrictionParameterF32(gamma, value float32, regime fc.Regime) (float32, error) {
	return result32(C.go_fanno_mach_from_friction_parameter_f32(single(gamma), single(value), branchCode(int(regime))))
}

func FannoMachFromTotalPressureRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_fanno_mach_from_total_pressure_ratio(double(gamma), double(ratio), branchCode(int(regime))))
}

func FannoMachFromTotalPressureRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_fanno_mach_from_total_pressure_ratio_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

func RayleighMachFromTotalTemperatureRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_rayleigh_mach_from_total_temperature_ratio(double(gamma), double(ratio), branchCode(int(regime))))
}

func RayleighMachFromTotalTemperatureRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_rayleigh_mach_from_total_temperature_ratio_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

func RayleighMachFromTotalPressureRatio(gamma, ratio float64, regime fc.Regime) (float64, error) {
	return result64(C.go_rayleigh_mach_from_total_pressure_ratio(double(gamma), double(ratio), branchCode(int(regime))))
}

func RayleighMachFromTotalPressureRatioF32(gamma, ratio float32, regime fc.Regime) (float32, error) {
	return result32(C.go_rayleigh_mach_from_total_pressure_ratio_f32(single(gamma), single(ratio), branchCode(int(regime))))
}

func ObliqueShockWaveAngle(gamma, mach, theta float64, branch fc.ShockBranch) (float64, error) {
	return result64(C.go_oblique_shock_wave_angle(double(gamma), double(mach), double(theta), branchCode(int(branch))))
}

func ObliqueShockWaveAngleF32(gamma, mach, theta float32, branch fc.ShockBranch) (float32, error) {
	return result32(C.go_oblique_shock_wave_angle_f32(single(gamma), single(mach), single(theta), branchCode(int(branch))))
}

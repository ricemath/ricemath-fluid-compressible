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

func result64(r C.rm_go_result64) (float64, error) {
	return float64(r.value), statusError(r.code, &r.detail, r.names)
}

func result32(r C.rm_go_result32) (float32, error) {
	return float32(r.value), statusError(r.code, &r.detail, r.names)
}

// IsentropicTemperatureRatio calls the f64 Rust isentropic_temperature_ratio relation through C.
func IsentropicTemperatureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_isentropic_temperature_ratio(C.double(gamma), C.double(mach)))
}

// IsentropicTemperatureRatioF32 calls the f32 Rust isentropic_temperature_ratio relation through C.
func IsentropicTemperatureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_isentropic_temperature_ratio_f32(C.float(gamma), C.float(mach)))
}

// IsentropicPressureRatio calls the f64 Rust isentropic_pressure_ratio relation through C.
func IsentropicPressureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_isentropic_pressure_ratio(C.double(gamma), C.double(mach)))
}

// IsentropicPressureRatioF32 calls the f32 Rust isentropic_pressure_ratio relation through C.
func IsentropicPressureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_isentropic_pressure_ratio_f32(C.float(gamma), C.float(mach)))
}

// IsentropicDensityRatio calls the f64 Rust isentropic_density_ratio relation through C.
func IsentropicDensityRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_isentropic_density_ratio(C.double(gamma), C.double(mach)))
}

// IsentropicDensityRatioF32 calls the f32 Rust isentropic_density_ratio relation through C.
func IsentropicDensityRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_isentropic_density_ratio_f32(C.float(gamma), C.float(mach)))
}

// IsentropicAreaRatio calls the f64 Rust isentropic_area_ratio relation through C.
func IsentropicAreaRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_isentropic_area_ratio(C.double(gamma), C.double(mach)))
}

// IsentropicAreaRatioF32 calls the f32 Rust isentropic_area_ratio relation through C.
func IsentropicAreaRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_isentropic_area_ratio_f32(C.float(gamma), C.float(mach)))
}

// IsentropicMachFromTemperatureRatio calls the f64 Rust isentropic_mach_from_temperature_ratio relation through C.
func IsentropicMachFromTemperatureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_isentropic_mach_from_temperature_ratio(C.double(gamma), C.double(ratio)))
}

// IsentropicMachFromTemperatureRatioF32 calls the f32 Rust isentropic_mach_from_temperature_ratio relation through C.
func IsentropicMachFromTemperatureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_isentropic_mach_from_temperature_ratio_f32(C.float(gamma), C.float(ratio)))
}

// IsentropicMachFromPressureRatio calls the f64 Rust isentropic_mach_from_pressure_ratio relation through C.
func IsentropicMachFromPressureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_isentropic_mach_from_pressure_ratio(C.double(gamma), C.double(ratio)))
}

// IsentropicMachFromPressureRatioF32 calls the f32 Rust isentropic_mach_from_pressure_ratio relation through C.
func IsentropicMachFromPressureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_isentropic_mach_from_pressure_ratio_f32(C.float(gamma), C.float(ratio)))
}

// IsentropicMachFromDensityRatio calls the f64 Rust isentropic_mach_from_density_ratio relation through C.
func IsentropicMachFromDensityRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_isentropic_mach_from_density_ratio(C.double(gamma), C.double(ratio)))
}

// IsentropicMachFromDensityRatioF32 calls the f32 Rust isentropic_mach_from_density_ratio relation through C.
func IsentropicMachFromDensityRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_isentropic_mach_from_density_ratio_f32(C.float(gamma), C.float(ratio)))
}

// IsentropicMachFromAreaRatio calls the f64 Rust isentropic_mach_from_area_ratio relation through C.
func IsentropicMachFromAreaRatio(gamma float64, ratio float64, regime fc.Regime) (float64, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result64(C.go_isentropic_mach_from_area_ratio(C.double(gamma), C.double(ratio), C.int32_t(regime)))
}

// IsentropicMachFromAreaRatioF32 calls the f32 Rust isentropic_mach_from_area_ratio relation through C.
func IsentropicMachFromAreaRatioF32(gamma float32, ratio float32, regime fc.Regime) (float32, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result32(C.go_isentropic_mach_from_area_ratio_f32(C.float(gamma), C.float(ratio), C.int32_t(regime)))
}

// NormalShockMach calls the f64 Rust normal_shock_mach relation through C.
func NormalShockMach(gamma float64, mach float64) (float64, error) {
	return result64(C.go_normal_shock_mach(C.double(gamma), C.double(mach)))
}

// NormalShockMachF32 calls the f32 Rust normal_shock_mach relation through C.
func NormalShockMachF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_normal_shock_mach_f32(C.float(gamma), C.float(mach)))
}

// NormalShockPressureRatio calls the f64 Rust normal_shock_pressure_ratio relation through C.
func NormalShockPressureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_normal_shock_pressure_ratio(C.double(gamma), C.double(mach)))
}

// NormalShockPressureRatioF32 calls the f32 Rust normal_shock_pressure_ratio relation through C.
func NormalShockPressureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_normal_shock_pressure_ratio_f32(C.float(gamma), C.float(mach)))
}

// NormalShockDensityRatio calls the f64 Rust normal_shock_density_ratio relation through C.
func NormalShockDensityRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_normal_shock_density_ratio(C.double(gamma), C.double(mach)))
}

// NormalShockDensityRatioF32 calls the f32 Rust normal_shock_density_ratio relation through C.
func NormalShockDensityRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_normal_shock_density_ratio_f32(C.float(gamma), C.float(mach)))
}

// NormalShockTemperatureRatio calls the f64 Rust normal_shock_temperature_ratio relation through C.
func NormalShockTemperatureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_normal_shock_temperature_ratio(C.double(gamma), C.double(mach)))
}

// NormalShockTemperatureRatioF32 calls the f32 Rust normal_shock_temperature_ratio relation through C.
func NormalShockTemperatureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_normal_shock_temperature_ratio_f32(C.float(gamma), C.float(mach)))
}

// NormalShockTotalPressureRatio calls the f64 Rust normal_shock_total_pressure_ratio relation through C.
func NormalShockTotalPressureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_normal_shock_total_pressure_ratio(C.double(gamma), C.double(mach)))
}

// NormalShockTotalPressureRatioF32 calls the f32 Rust normal_shock_total_pressure_ratio relation through C.
func NormalShockTotalPressureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_normal_shock_total_pressure_ratio_f32(C.float(gamma), C.float(mach)))
}

// NormalShockPitotRatio calls the f64 Rust normal_shock_pitot_ratio relation through C.
func NormalShockPitotRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_normal_shock_pitot_ratio(C.double(gamma), C.double(mach)))
}

// NormalShockPitotRatioF32 calls the f32 Rust normal_shock_pitot_ratio relation through C.
func NormalShockPitotRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_normal_shock_pitot_ratio_f32(C.float(gamma), C.float(mach)))
}

// ObliqueShockDeflection calls the f64 Rust oblique_shock_deflection relation through C.
func ObliqueShockDeflection(gamma float64, mach float64, beta float64) (float64, error) {
	return result64(C.go_oblique_shock_deflection(C.double(gamma), C.double(mach), C.double(beta)))
}

// ObliqueShockDeflectionF32 calls the f32 Rust oblique_shock_deflection relation through C.
func ObliqueShockDeflectionF32(gamma float32, mach float32, beta float32) (float32, error) {
	return result32(C.go_oblique_shock_deflection_f32(C.float(gamma), C.float(mach), C.float(beta)))
}

// ObliqueShockDownstreamMach calls the f64 Rust oblique_shock_downstream_mach relation through C.
func ObliqueShockDownstreamMach(gamma float64, mach float64, beta float64) (float64, error) {
	return result64(C.go_oblique_shock_downstream_mach(C.double(gamma), C.double(mach), C.double(beta)))
}

// ObliqueShockDownstreamMachF32 calls the f32 Rust oblique_shock_downstream_mach relation through C.
func ObliqueShockDownstreamMachF32(gamma float32, mach float32, beta float32) (float32, error) {
	return result32(C.go_oblique_shock_downstream_mach_f32(C.float(gamma), C.float(mach), C.float(beta)))
}

// ObliqueShockMaxDeflection calls the f64 Rust oblique_shock_max_deflection relation through C.
func ObliqueShockMaxDeflection(gamma float64, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_max_deflection(C.double(gamma), C.double(mach)))
}

// ObliqueShockMaxDeflectionF32 calls the f32 Rust oblique_shock_max_deflection relation through C.
func ObliqueShockMaxDeflectionF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_max_deflection_f32(C.float(gamma), C.float(mach)))
}

// ObliqueShockMaxDeflectionWaveAngle calls the f64 Rust oblique_shock_max_deflection_wave_angle relation through C.
func ObliqueShockMaxDeflectionWaveAngle(gamma float64, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_max_deflection_wave_angle(C.double(gamma), C.double(mach)))
}

// ObliqueShockMaxDeflectionWaveAngleF32 calls the f32 Rust oblique_shock_max_deflection_wave_angle relation through C.
func ObliqueShockMaxDeflectionWaveAngleF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_max_deflection_wave_angle_f32(C.float(gamma), C.float(mach)))
}

// ObliqueShockSonicWaveAngle calls the f64 Rust oblique_shock_sonic_wave_angle relation through C.
func ObliqueShockSonicWaveAngle(gamma float64, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_sonic_wave_angle(C.double(gamma), C.double(mach)))
}

// ObliqueShockSonicWaveAngleF32 calls the f32 Rust oblique_shock_sonic_wave_angle relation through C.
func ObliqueShockSonicWaveAngleF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_sonic_wave_angle_f32(C.float(gamma), C.float(mach)))
}

// ObliqueShockSonicDeflection calls the f64 Rust oblique_shock_sonic_deflection relation through C.
func ObliqueShockSonicDeflection(gamma float64, mach float64) (float64, error) {
	return result64(C.go_oblique_shock_sonic_deflection(C.double(gamma), C.double(mach)))
}

// ObliqueShockSonicDeflectionF32 calls the f32 Rust oblique_shock_sonic_deflection relation through C.
func ObliqueShockSonicDeflectionF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_oblique_shock_sonic_deflection_f32(C.float(gamma), C.float(mach)))
}

// PrandtlMeyerAngle calls the f64 Rust prandtl_meyer_angle relation through C.
func PrandtlMeyerAngle(gamma float64, mach float64) (float64, error) {
	return result64(C.go_prandtl_meyer_angle(C.double(gamma), C.double(mach)))
}

// PrandtlMeyerAngleF32 calls the f32 Rust prandtl_meyer_angle relation through C.
func PrandtlMeyerAngleF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_prandtl_meyer_angle_f32(C.float(gamma), C.float(mach)))
}

// PrandtlMeyerMaxAngle calls the f64 Rust prandtl_meyer_max_angle relation through C.
func PrandtlMeyerMaxAngle(gamma float64) (float64, error) {
	return result64(C.go_prandtl_meyer_max_angle(C.double(gamma)))
}

// PrandtlMeyerMaxAngleF32 calls the f32 Rust prandtl_meyer_max_angle relation through C.
func PrandtlMeyerMaxAngleF32(gamma float32) (float32, error) {
	return result32(C.go_prandtl_meyer_max_angle_f32(C.float(gamma)))
}

// PrandtlMeyerMach calls the f64 Rust prandtl_meyer_mach relation through C.
func PrandtlMeyerMach(gamma float64, nu float64) (float64, error) {
	return result64(C.go_prandtl_meyer_mach(C.double(gamma), C.double(nu)))
}

// PrandtlMeyerMachF32 calls the f32 Rust prandtl_meyer_mach relation through C.
func PrandtlMeyerMachF32(gamma float32, nu float32) (float32, error) {
	return result32(C.go_prandtl_meyer_mach_f32(C.float(gamma), C.float(nu)))
}

// ExpansionFanMach calls the f64 Rust expansion_fan_mach relation through C.
func ExpansionFanMach(gamma float64, mach float64, turn float64) (float64, error) {
	return result64(C.go_expansion_fan_mach(C.double(gamma), C.double(mach), C.double(turn)))
}

// ExpansionFanMachF32 calls the f32 Rust expansion_fan_mach relation through C.
func ExpansionFanMachF32(gamma float32, mach float32, turn float32) (float32, error) {
	return result32(C.go_expansion_fan_mach_f32(C.float(gamma), C.float(mach), C.float(turn)))
}

// MachAngle calls the f64 Rust mach_angle relation through C.
func MachAngle(mach float64) (float64, error) {
	return result64(C.go_mach_angle(C.double(mach)))
}

// MachAngleF32 calls the f32 Rust mach_angle relation through C.
func MachAngleF32(mach float32) (float32, error) {
	return result32(C.go_mach_angle_f32(C.float(mach)))
}

// FannoTemperatureRatio calls the f64 Rust fanno_temperature_ratio relation through C.
func FannoTemperatureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_fanno_temperature_ratio(C.double(gamma), C.double(mach)))
}

// FannoTemperatureRatioF32 calls the f32 Rust fanno_temperature_ratio relation through C.
func FannoTemperatureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_fanno_temperature_ratio_f32(C.float(gamma), C.float(mach)))
}

// FannoPressureRatio calls the f64 Rust fanno_pressure_ratio relation through C.
func FannoPressureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_fanno_pressure_ratio(C.double(gamma), C.double(mach)))
}

// FannoPressureRatioF32 calls the f32 Rust fanno_pressure_ratio relation through C.
func FannoPressureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_fanno_pressure_ratio_f32(C.float(gamma), C.float(mach)))
}

// FannoDensityRatio calls the f64 Rust fanno_density_ratio relation through C.
func FannoDensityRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_fanno_density_ratio(C.double(gamma), C.double(mach)))
}

// FannoDensityRatioF32 calls the f32 Rust fanno_density_ratio relation through C.
func FannoDensityRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_fanno_density_ratio_f32(C.float(gamma), C.float(mach)))
}

// FannoVelocityRatio calls the f64 Rust fanno_velocity_ratio relation through C.
func FannoVelocityRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_fanno_velocity_ratio(C.double(gamma), C.double(mach)))
}

// FannoVelocityRatioF32 calls the f32 Rust fanno_velocity_ratio relation through C.
func FannoVelocityRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_fanno_velocity_ratio_f32(C.float(gamma), C.float(mach)))
}

// FannoTotalPressureRatio calls the f64 Rust fanno_total_pressure_ratio relation through C.
func FannoTotalPressureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_fanno_total_pressure_ratio(C.double(gamma), C.double(mach)))
}

// FannoTotalPressureRatioF32 calls the f32 Rust fanno_total_pressure_ratio relation through C.
func FannoTotalPressureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_fanno_total_pressure_ratio_f32(C.float(gamma), C.float(mach)))
}

// FannoFrictionParameter calls the f64 Rust fanno_friction_parameter relation through C.
func FannoFrictionParameter(gamma float64, mach float64) (float64, error) {
	return result64(C.go_fanno_friction_parameter(C.double(gamma), C.double(mach)))
}

// FannoFrictionParameterF32 calls the f32 Rust fanno_friction_parameter relation through C.
func FannoFrictionParameterF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_fanno_friction_parameter_f32(C.float(gamma), C.float(mach)))
}

// RayleighPressureRatio calls the f64 Rust rayleigh_pressure_ratio relation through C.
func RayleighPressureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_rayleigh_pressure_ratio(C.double(gamma), C.double(mach)))
}

// RayleighPressureRatioF32 calls the f32 Rust rayleigh_pressure_ratio relation through C.
func RayleighPressureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_rayleigh_pressure_ratio_f32(C.float(gamma), C.float(mach)))
}

// RayleighTemperatureRatio calls the f64 Rust rayleigh_temperature_ratio relation through C.
func RayleighTemperatureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_rayleigh_temperature_ratio(C.double(gamma), C.double(mach)))
}

// RayleighTemperatureRatioF32 calls the f32 Rust rayleigh_temperature_ratio relation through C.
func RayleighTemperatureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_rayleigh_temperature_ratio_f32(C.float(gamma), C.float(mach)))
}

// RayleighDensityRatio calls the f64 Rust rayleigh_density_ratio relation through C.
func RayleighDensityRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_rayleigh_density_ratio(C.double(gamma), C.double(mach)))
}

// RayleighDensityRatioF32 calls the f32 Rust rayleigh_density_ratio relation through C.
func RayleighDensityRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_rayleigh_density_ratio_f32(C.float(gamma), C.float(mach)))
}

// RayleighVelocityRatio calls the f64 Rust rayleigh_velocity_ratio relation through C.
func RayleighVelocityRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_rayleigh_velocity_ratio(C.double(gamma), C.double(mach)))
}

// RayleighVelocityRatioF32 calls the f32 Rust rayleigh_velocity_ratio relation through C.
func RayleighVelocityRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_rayleigh_velocity_ratio_f32(C.float(gamma), C.float(mach)))
}

// RayleighTotalTemperatureRatio calls the f64 Rust rayleigh_total_temperature_ratio relation through C.
func RayleighTotalTemperatureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_rayleigh_total_temperature_ratio(C.double(gamma), C.double(mach)))
}

// RayleighTotalTemperatureRatioF32 calls the f32 Rust rayleigh_total_temperature_ratio relation through C.
func RayleighTotalTemperatureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_rayleigh_total_temperature_ratio_f32(C.float(gamma), C.float(mach)))
}

// RayleighTotalPressureRatio calls the f64 Rust rayleigh_total_pressure_ratio relation through C.
func RayleighTotalPressureRatio(gamma float64, mach float64) (float64, error) {
	return result64(C.go_rayleigh_total_pressure_ratio(C.double(gamma), C.double(mach)))
}

// RayleighTotalPressureRatioF32 calls the f32 Rust rayleigh_total_pressure_ratio relation through C.
func RayleighTotalPressureRatioF32(gamma float32, mach float32) (float32, error) {
	return result32(C.go_rayleigh_total_pressure_ratio_f32(C.float(gamma), C.float(mach)))
}

// NormalShockMachFromPressureRatio calls the f64 Rust normal_shock_mach_from_pressure_ratio relation through C.
func NormalShockMachFromPressureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_pressure_ratio(C.double(gamma), C.double(ratio)))
}

// NormalShockMachFromPressureRatioF32 calls the f32 Rust normal_shock_mach_from_pressure_ratio relation through C.
func NormalShockMachFromPressureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_pressure_ratio_f32(C.float(gamma), C.float(ratio)))
}

// NormalShockMachFromDensityRatio calls the f64 Rust normal_shock_mach_from_density_ratio relation through C.
func NormalShockMachFromDensityRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_density_ratio(C.double(gamma), C.double(ratio)))
}

// NormalShockMachFromDensityRatioF32 calls the f32 Rust normal_shock_mach_from_density_ratio relation through C.
func NormalShockMachFromDensityRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_density_ratio_f32(C.float(gamma), C.float(ratio)))
}

// NormalShockMachFromTemperatureRatio calls the f64 Rust normal_shock_mach_from_temperature_ratio relation through C.
func NormalShockMachFromTemperatureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_temperature_ratio(C.double(gamma), C.double(ratio)))
}

// NormalShockMachFromTemperatureRatioF32 calls the f32 Rust normal_shock_mach_from_temperature_ratio relation through C.
func NormalShockMachFromTemperatureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_temperature_ratio_f32(C.float(gamma), C.float(ratio)))
}

// NormalShockMachFromTotalPressureRatio calls the f64 Rust normal_shock_mach_from_total_pressure_ratio relation through C.
func NormalShockMachFromTotalPressureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_total_pressure_ratio(C.double(gamma), C.double(ratio)))
}

// NormalShockMachFromTotalPressureRatioF32 calls the f32 Rust normal_shock_mach_from_total_pressure_ratio relation through C.
func NormalShockMachFromTotalPressureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_total_pressure_ratio_f32(C.float(gamma), C.float(ratio)))
}

// NormalShockMachFromDownstreamMach calls the f64 Rust normal_shock_mach_from_downstream_mach relation through C.
func NormalShockMachFromDownstreamMach(gamma float64, mach2 float64) (float64, error) {
	return result64(C.go_normal_shock_mach_from_downstream_mach(C.double(gamma), C.double(mach2)))
}

// NormalShockMachFromDownstreamMachF32 calls the f32 Rust normal_shock_mach_from_downstream_mach relation through C.
func NormalShockMachFromDownstreamMachF32(gamma float32, mach2 float32) (float32, error) {
	return result32(C.go_normal_shock_mach_from_downstream_mach_f32(C.float(gamma), C.float(mach2)))
}

// FannoMachFromTemperatureRatio calls the f64 Rust fanno_mach_from_temperature_ratio relation through C.
func FannoMachFromTemperatureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_fanno_mach_from_temperature_ratio(C.double(gamma), C.double(ratio)))
}

// FannoMachFromTemperatureRatioF32 calls the f32 Rust fanno_mach_from_temperature_ratio relation through C.
func FannoMachFromTemperatureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_fanno_mach_from_temperature_ratio_f32(C.float(gamma), C.float(ratio)))
}

// FannoMachFromPressureRatio calls the f64 Rust fanno_mach_from_pressure_ratio relation through C.
func FannoMachFromPressureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_fanno_mach_from_pressure_ratio(C.double(gamma), C.double(ratio)))
}

// FannoMachFromPressureRatioF32 calls the f32 Rust fanno_mach_from_pressure_ratio relation through C.
func FannoMachFromPressureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_fanno_mach_from_pressure_ratio_f32(C.float(gamma), C.float(ratio)))
}

// RayleighMachFromPressureRatio calls the f64 Rust rayleigh_mach_from_pressure_ratio relation through C.
func RayleighMachFromPressureRatio(gamma float64, ratio float64) (float64, error) {
	return result64(C.go_rayleigh_mach_from_pressure_ratio(C.double(gamma), C.double(ratio)))
}

// RayleighMachFromPressureRatioF32 calls the f32 Rust rayleigh_mach_from_pressure_ratio relation through C.
func RayleighMachFromPressureRatioF32(gamma float32, ratio float32) (float32, error) {
	return result32(C.go_rayleigh_mach_from_pressure_ratio_f32(C.float(gamma), C.float(ratio)))
}

// FannoMachFromFrictionParameter calls the f64 Rust fanno_mach_from_friction_parameter relation through C.
func FannoMachFromFrictionParameter(gamma float64, value float64, regime fc.Regime) (float64, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result64(C.go_fanno_mach_from_friction_parameter(C.double(gamma), C.double(value), C.int32_t(regime)))
}

// FannoMachFromFrictionParameterF32 calls the f32 Rust fanno_mach_from_friction_parameter relation through C.
func FannoMachFromFrictionParameterF32(gamma float32, value float32, regime fc.Regime) (float32, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result32(C.go_fanno_mach_from_friction_parameter_f32(C.float(gamma), C.float(value), C.int32_t(regime)))
}

// FannoMachFromTotalPressureRatio calls the f64 Rust fanno_mach_from_total_pressure_ratio relation through C.
func FannoMachFromTotalPressureRatio(gamma float64, ratio float64, regime fc.Regime) (float64, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result64(C.go_fanno_mach_from_total_pressure_ratio(C.double(gamma), C.double(ratio), C.int32_t(regime)))
}

// FannoMachFromTotalPressureRatioF32 calls the f32 Rust fanno_mach_from_total_pressure_ratio relation through C.
func FannoMachFromTotalPressureRatioF32(gamma float32, ratio float32, regime fc.Regime) (float32, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result32(C.go_fanno_mach_from_total_pressure_ratio_f32(C.float(gamma), C.float(ratio), C.int32_t(regime)))
}

// RayleighMachFromTotalTemperatureRatio calls the f64 Rust rayleigh_mach_from_total_temperature_ratio relation through C.
func RayleighMachFromTotalTemperatureRatio(gamma float64, ratio float64, regime fc.Regime) (float64, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result64(C.go_rayleigh_mach_from_total_temperature_ratio(C.double(gamma), C.double(ratio), C.int32_t(regime)))
}

// RayleighMachFromTotalTemperatureRatioF32 calls the f32 Rust rayleigh_mach_from_total_temperature_ratio relation through C.
func RayleighMachFromTotalTemperatureRatioF32(gamma float32, ratio float32, regime fc.Regime) (float32, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result32(C.go_rayleigh_mach_from_total_temperature_ratio_f32(C.float(gamma), C.float(ratio), C.int32_t(regime)))
}

// RayleighMachFromTotalPressureRatio calls the f64 Rust rayleigh_mach_from_total_pressure_ratio relation through C.
func RayleighMachFromTotalPressureRatio(gamma float64, ratio float64, regime fc.Regime) (float64, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result64(C.go_rayleigh_mach_from_total_pressure_ratio(C.double(gamma), C.double(ratio), C.int32_t(regime)))
}

// RayleighMachFromTotalPressureRatioF32 calls the f32 Rust rayleigh_mach_from_total_pressure_ratio relation through C.
func RayleighMachFromTotalPressureRatioF32(gamma float32, ratio float32, regime fc.Regime) (float32, error) {
	if regime != 0 && regime != 1 {
		return 0, &fc.InvalidInputError{Name: "regime", Reason: "must select a valid regime"}
	}
	return result32(C.go_rayleigh_mach_from_total_pressure_ratio_f32(C.float(gamma), C.float(ratio), C.int32_t(regime)))
}

// ObliqueShockWaveAngle calls the f64 Rust oblique_shock_wave_angle relation through C.
func ObliqueShockWaveAngle(gamma float64, mach float64, theta float64, branch fc.ShockBranch) (float64, error) {
	if branch != 0 && branch != 1 {
		return 0, &fc.InvalidInputError{Name: "branch", Reason: "must select a valid branch"}
	}
	return result64(C.go_oblique_shock_wave_angle(C.double(gamma), C.double(mach), C.double(theta), C.int32_t(branch)))
}

// ObliqueShockWaveAngleF32 calls the f32 Rust oblique_shock_wave_angle relation through C.
func ObliqueShockWaveAngleF32(gamma float32, mach float32, theta float32, branch fc.ShockBranch) (float32, error) {
	if branch != 0 && branch != 1 {
		return 0, &fc.InvalidInputError{Name: "branch", Reason: "must select a valid branch"}
	}
	return result32(C.go_oblique_shock_wave_angle_f32(C.float(gamma), C.float(mach), C.float(theta), C.int32_t(branch)))
}

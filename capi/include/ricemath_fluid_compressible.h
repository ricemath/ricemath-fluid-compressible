/*
 * C99 interface to the ricemath-fluid-compressible library.
 *
 * Error kinds (the low 8 bits of each compute return code):
 *   RM_COMP_OK              0  success
 *   RM_COMP_INVALID_INPUT   1  an input is outside its domain
 *   RM_COMP_NO_VALUE        2  no finite value exists for the inputs
 *   RM_COMP_NO_CONVERGENCE  3  the solver did not converge
 *   RM_COMP_NULL_POINTER    4  the output pointer is null
 *   RM_COMP_PANIC           5  the core call panicked
 *   RM_COMP_UNKNOWN_ERROR   6  an unrecognized core error
 *
 * Regime codes: RM_COMP_SUBSONIC 0, RM_COMP_SUPERSONIC 1.
 * Shock branch codes: RM_COMP_WEAK 0, RM_COMP_STRONG 1.
 * Output: status 0 writes *out. Another status does not write it.
 * A non-null out must point to one aligned, writable value.
 * Order of checks: a null out first, then regime or branch, then the inputs in
 * the order of the arguments (gamma first).
 * Codes: 0 is success; otherwise kind + 256 * (position + 1), where
 * position is the zero-based argument position, including output pointers.
 * Without a matching argument the position part is zero (code is kind alone).
 * Names match the C argument names exactly; there are no aliases.
 * Most calls: gamma 0, mach/ratio/value/nu/mach2 1, out 2.
 * Three floating inputs: gamma 0, mach 1, beta/turn 2, out 3.
 * Regime calls: gamma 0, ratio/value 1, regime 2, out 3.
 * Wave angle: gamma 0, mach 1, theta 2, branch 3, out 4.
 * Mach angle: mach 0, out 1. Maximum Prandtl-Meyer angle: gamma 0, out 1.
 * Null out uses kind 4 and its position. Panic is 5; unknown core error is 6.
 * Threads: no state; a code can be decoded on any thread, after other calls.
 * Decode kind with rm_comp_error_kind, its name with rm_comp_error_kind_name,
 * and position with (code >> 8) - 1 (-1 means no argument). No reason text.
 * Units: ratios have no unit; angles are in radians.
 * Returned strings are static. Do not free them.
 */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_H
#define RICEMATH_FLUID_COMPRESSIBLE_H

#include <stdint.h>
#define RM_COMP_OK 0
#define RM_COMP_INVALID_INPUT 1
#define RM_COMP_NO_VALUE 2
#define RM_COMP_NO_CONVERGENCE 3
#define RM_COMP_NULL_POINTER 4
#define RM_COMP_PANIC 5
#define RM_COMP_UNKNOWN_ERROR 6
#define RM_COMP_SUBSONIC 0
#define RM_COMP_SUPERSONIC 1
#define RM_COMP_WEAK 0
#define RM_COMP_STRONG 1

#ifdef __cplusplus
extern "C" {
#endif

/* Isentropic flow. */
int32_t rm_comp_isentropic_temperature_ratio(double gamma, double mach, double *out);
int32_t rm_comp_isentropic_temperature_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_isentropic_pressure_ratio(double gamma, double mach, double *out);
int32_t rm_comp_isentropic_pressure_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_isentropic_density_ratio(double gamma, double mach, double *out);
int32_t rm_comp_isentropic_density_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_isentropic_area_ratio(double gamma, double mach, double *out);
int32_t rm_comp_isentropic_area_ratio_f32(float gamma, float mach, float *out);
/* Isentropic flow, inverse. */
int32_t rm_comp_isentropic_mach_from_temperature_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_isentropic_mach_from_temperature_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_isentropic_mach_from_pressure_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_isentropic_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_isentropic_mach_from_density_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_isentropic_mach_from_density_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_isentropic_mach_from_area_ratio(double gamma, double ratio, int32_t regime, double *out);
int32_t rm_comp_isentropic_mach_from_area_ratio_f32(float gamma, float ratio, int32_t regime, float *out);
/* Normal shock. */
int32_t rm_comp_normal_shock_mach(double gamma, double mach, double *out);
int32_t rm_comp_normal_shock_mach_f32(float gamma, float mach, float *out);
int32_t rm_comp_normal_shock_pressure_ratio(double gamma, double mach, double *out);
int32_t rm_comp_normal_shock_pressure_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_normal_shock_density_ratio(double gamma, double mach, double *out);
int32_t rm_comp_normal_shock_density_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_normal_shock_temperature_ratio(double gamma, double mach, double *out);
int32_t rm_comp_normal_shock_temperature_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_normal_shock_total_pressure_ratio(double gamma, double mach, double *out);
int32_t rm_comp_normal_shock_total_pressure_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_normal_shock_pitot_ratio(double gamma, double mach, double *out);
int32_t rm_comp_normal_shock_pitot_ratio_f32(float gamma, float mach, float *out);
/* Oblique shock. */
int32_t rm_comp_oblique_shock_deflection(double gamma, double mach, double beta, double *out);
int32_t rm_comp_oblique_shock_deflection_f32(float gamma, float mach, float beta, float *out);
int32_t rm_comp_oblique_shock_downstream_mach(double gamma, double mach, double beta, double *out);
int32_t rm_comp_oblique_shock_downstream_mach_f32(float gamma, float mach, float beta, float *out);
int32_t rm_comp_oblique_shock_max_deflection(double gamma, double mach, double *out);
int32_t rm_comp_oblique_shock_max_deflection_f32(float gamma, float mach, float *out);
int32_t rm_comp_oblique_shock_max_deflection_wave_angle(double gamma, double mach, double *out);
int32_t rm_comp_oblique_shock_max_deflection_wave_angle_f32(float gamma, float mach, float *out);
int32_t rm_comp_oblique_shock_sonic_wave_angle(double gamma, double mach, double *out);
int32_t rm_comp_oblique_shock_sonic_wave_angle_f32(float gamma, float mach, float *out);
int32_t rm_comp_oblique_shock_sonic_deflection(double gamma, double mach, double *out);
int32_t rm_comp_oblique_shock_sonic_deflection_f32(float gamma, float mach, float *out);
/* Prandtl-Meyer. */
int32_t rm_comp_prandtl_meyer_angle(double gamma, double mach, double *out);
int32_t rm_comp_prandtl_meyer_angle_f32(float gamma, float mach, float *out);
int32_t rm_comp_prandtl_meyer_max_angle(double gamma, double *out);
int32_t rm_comp_prandtl_meyer_max_angle_f32(float gamma, float *out);
int32_t rm_comp_prandtl_meyer_mach(double gamma, double nu, double *out);
int32_t rm_comp_prandtl_meyer_mach_f32(float gamma, float nu, float *out);
int32_t rm_comp_expansion_fan_mach(double gamma, double mach, double turn, double *out);
int32_t rm_comp_expansion_fan_mach_f32(float gamma, float mach, float turn, float *out);
int32_t rm_comp_mach_angle(double mach, double *out);
int32_t rm_comp_mach_angle_f32(float mach, float *out);
/* Fanno flow. */
int32_t rm_comp_fanno_temperature_ratio(double gamma, double mach, double *out);
int32_t rm_comp_fanno_temperature_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_fanno_pressure_ratio(double gamma, double mach, double *out);
int32_t rm_comp_fanno_pressure_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_fanno_density_ratio(double gamma, double mach, double *out);
int32_t rm_comp_fanno_density_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_fanno_velocity_ratio(double gamma, double mach, double *out);
int32_t rm_comp_fanno_velocity_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_fanno_total_pressure_ratio(double gamma, double mach, double *out);
int32_t rm_comp_fanno_total_pressure_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_fanno_friction_parameter(double gamma, double mach, double *out);
int32_t rm_comp_fanno_friction_parameter_f32(float gamma, float mach, float *out);
/* Rayleigh flow. */
int32_t rm_comp_rayleigh_pressure_ratio(double gamma, double mach, double *out);
int32_t rm_comp_rayleigh_pressure_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_rayleigh_temperature_ratio(double gamma, double mach, double *out);
int32_t rm_comp_rayleigh_temperature_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_rayleigh_density_ratio(double gamma, double mach, double *out);
int32_t rm_comp_rayleigh_density_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_rayleigh_velocity_ratio(double gamma, double mach, double *out);
int32_t rm_comp_rayleigh_velocity_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_rayleigh_total_temperature_ratio(double gamma, double mach, double *out);
int32_t rm_comp_rayleigh_total_temperature_ratio_f32(float gamma, float mach, float *out);
int32_t rm_comp_rayleigh_total_pressure_ratio(double gamma, double mach, double *out);
int32_t rm_comp_rayleigh_total_pressure_ratio_f32(float gamma, float mach, float *out);
/* Normal shock, inverse. */
int32_t rm_comp_normal_shock_mach_from_pressure_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_normal_shock_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_normal_shock_mach_from_density_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_normal_shock_mach_from_density_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_normal_shock_mach_from_temperature_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_normal_shock_mach_from_temperature_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_normal_shock_mach_from_total_pressure_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_normal_shock_mach_from_total_pressure_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_normal_shock_mach_from_downstream_mach(double gamma, double mach2, double *out);
int32_t rm_comp_normal_shock_mach_from_downstream_mach_f32(float gamma, float mach2, float *out);
/* Fanno flow, inverse. */
int32_t rm_comp_fanno_mach_from_temperature_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_fanno_mach_from_temperature_ratio_f32(float gamma, float ratio, float *out);
int32_t rm_comp_fanno_mach_from_pressure_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_fanno_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out);
/* Rayleigh flow, inverse. */
int32_t rm_comp_rayleigh_mach_from_pressure_ratio(double gamma, double ratio, double *out);
int32_t rm_comp_rayleigh_mach_from_pressure_ratio_f32(float gamma, float ratio, float *out);
/* Fanno flow, inverse with a regime. */
int32_t rm_comp_fanno_mach_from_friction_parameter(double gamma, double value, int32_t regime, double *out);
int32_t rm_comp_fanno_mach_from_friction_parameter_f32(float gamma, float value, int32_t regime, float *out);
int32_t rm_comp_fanno_mach_from_total_pressure_ratio(double gamma, double ratio, int32_t regime, double *out);
int32_t rm_comp_fanno_mach_from_total_pressure_ratio_f32(float gamma, float ratio, int32_t regime, float *out);
/* Rayleigh flow, inverse with a regime. */
int32_t rm_comp_rayleigh_mach_from_total_temperature_ratio(double gamma, double ratio, int32_t regime, double *out);
int32_t rm_comp_rayleigh_mach_from_total_temperature_ratio_f32(float gamma, float ratio, int32_t regime, float *out);
int32_t rm_comp_rayleigh_mach_from_total_pressure_ratio(double gamma, double ratio, int32_t regime, double *out);
int32_t rm_comp_rayleigh_mach_from_total_pressure_ratio_f32(float gamma, float ratio, int32_t regime, float *out);
/* Oblique wave angle. */
int32_t rm_comp_oblique_shock_wave_angle(double gamma, double mach, double theta, int32_t branch, double *out);
int32_t rm_comp_oblique_shock_wave_angle_f32(float gamma, float mach, float theta, int32_t branch, float *out);
/* Error decoding and strings. */
int32_t rm_comp_error_kind(int32_t code);
const char *rm_comp_error_kind_name(int32_t code);
const char *rm_comp_status_name(int32_t status);
const char *rm_comp_version(void);
#ifdef __cplusplus
}
#endif
#endif /* RICEMATH_FLUID_COMPRESSIBLE_H */

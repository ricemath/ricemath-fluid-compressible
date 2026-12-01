/*
 * C99 interface to the ricemath-fluid-compressible library.
 *
 * Status codes (each compute function returns one):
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
 *
 * Output: status 0 writes *out. Another status does not write it.
 * A non-null out must point to one aligned, writable value.
 *
 * Order of checks: a null out first, then regime or branch, then the inputs in
 * the order of the arguments (gamma first).
 *
 * Error record: rm_comp_last_error gives the record of the last compute call of
 * the calling thread. A successful call leaves status 0. An invalid input fills
 * name and reason; a null out fills name; no value and no convergence fill
 * reason. rm_comp_last_error does not change the record. It returns 0, or 4 for
 * a null out.
 *
 * Threads: there is no state that two threads share.
 *
 * Units: ratios have no unit; angles are in radians.
 *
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

/* Size 128; offsets 0, 4, 32. Both texts end with a zero byte. */
typedef struct rm_comp_error { int32_t status; char name[28]; char reason[96]; } rm_comp_error;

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
/* Error record and strings. */
int32_t rm_comp_last_error(rm_comp_error *out);
const char *rm_comp_status_name(int32_t status);
const char *rm_comp_version(void);

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_FLUID_COMPRESSIBLE_H */

/*
 * C99 interface to the conical-shock, shock-polar, reflected-shock and
 * vibrational-gas functions of ricemath-fluid-compressible.
 *
 * Status codes, details and branch codes are those of
 * ricemath_fluid_compressible.h. Status 0 writes all results to out; another
 * status writes nothing. Angles are in radians. theta_v is the vibration
 * temperature, in the unit of the temperatures.
 * Positions in error codes are zero-based argument positions. An error that
 * names no C argument ("value" for theta_v and the temperatures) gives the kind
 * alone, with the name in detail->field.
 */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_X28_H
#define RICEMATH_FLUID_COMPRESSIBLE_X28_H

#include "ricemath_fluid_compressible.h"

#ifdef __cplusplus
extern "C" {
#endif

/* out[3]: cone angle, surface Mach number, p_cone/p1. */
int32_t rm_comp_conical_shock_flow_taylor_maccoll(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_flow_taylor_maccoll_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
/* out[1]: largest cone angle with an attached shock. */
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll(double gamma, double mach, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
/* out[1]: wave angle of a cone of half angle theta. */
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll(double gamma, double mach, double theta, int32_t branch, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll_f32(float gamma, float mach, float theta, int32_t branch, float *out, rm_comp_error_detail *detail);
/* out[2]: u/V1, v/V1. */
int32_t rm_comp_shock_polar_velocity(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_velocity_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
/* out[2]: deflection, p2/p1. */
int32_t rm_comp_shock_polar_pressure(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_pressure_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
/* out[6]: deflection, intermediate Mach number, reflected wave angle, wall angle,
 * downstream Mach number, p3/p1. */
int32_t rm_comp_oblique_shock_regular_reflection(double gamma, double mach, double beta, int32_t branch, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_oblique_shock_regular_reflection_f32(float gamma, float mach, float beta, int32_t branch, float *out, rm_comp_error_detail *detail);
/* out[1]: p5/p2; mach is the incident shock Mach number. */
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
/* out[1]: ratio of specific heats. */
int32_t rm_comp_vibrational_gamma(double gamma, double theta_v, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_gamma_f32(float gamma, float theta_v, float temperature, float *out, rm_comp_error_detail *detail);
/* out[1]: Mach number. */
int32_t rm_comp_vibrational_isentropic_mach(double gamma, double theta_v, double total_temperature, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_mach_f32(float gamma, float theta_v, float total_temperature, float temperature, float *out, rm_comp_error_detail *detail);
/* out[1]: p/p0. */
int32_t rm_comp_vibrational_isentropic_pressure_ratio(double gamma, double theta_v, double total_temperature, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_pressure_ratio_f32(float gamma, float theta_v, float total_temperature, float temperature, float *out, rm_comp_error_detail *detail);
/* out[3]: pressure ratio, density ratio, temperature ratio. */
int32_t rm_comp_vibrational_normal_shock(double gamma, double theta_v, double mach, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_normal_shock_f32(float gamma, float theta_v, float mach, float temperature, float *out, rm_comp_error_detail *detail);

#ifdef __cplusplus
}
#endif

#endif

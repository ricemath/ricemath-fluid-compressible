/*
 * C99 X28. Codes: ricemath_fluid_compressible.h. Only status 0 writes to out. Angles in radians.
 * out. Cone flow: cone angle, surface Mach, p_cone/p1. Polar velocity: u/V1, v/V1. Polar
 * pressure: deflection, p2/p1. Reflection: deflection, intermediate Mach, reflected wave angle,
 * wall angle, downstream Mach, p3/p1. Vibrational shock: p, density, T ratios. */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_X28_H
#define RICEMATH_FLUID_COMPRESSIBLE_X28_H
#include "ricemath_fluid_compressible.h"
#ifdef __cplusplus
extern "C" {
#endif
/* T is the real type, P the pointer to it, S the name suffix. */
#define RM_COMP_X28_DECLARE(T, P, S) \
int32_t rm_comp_conical_shock_flow_taylor_maccoll##S(T gamma, T mach, T beta, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll##S(T gamma, T mach, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll##S(T gamma, T mach, T theta, int32_t branch, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_shock_polar_velocity##S(T gamma, T mach, T beta, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_shock_polar_pressure##S(T gamma, T mach, T beta, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_oblique_shock_regular_reflection##S(T gamma, T mach, T beta, int32_t branch, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio##S(T gamma, T mach, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_gamma##S(T gamma, T theta_v, T temperature, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_isentropic_mach##S(T gamma, T theta_v, T total_temperature, T temperature, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_isentropic_pressure_ratio##S(T gamma, T theta_v, T total_temperature, T temperature, P out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_normal_shock##S(T gamma, T theta_v, T mach, T temperature, P out, rm_comp_error_detail *detail);
RM_COMP_X28_DECLARE(double, double *, )
RM_COMP_X28_DECLARE(float, float *, _f32)

/* Explicit prototypes of the functions above, so that a plain-text reader of this header
 * (tools/check_c_exports.py) lists every exported name. Same signatures as the macro. */
int32_t rm_comp_conical_shock_flow_taylor_maccoll(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_flow_taylor_maccoll_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll(double gamma, double mach, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll(double gamma, double mach, double theta, int32_t branch, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll_f32(float gamma, float mach, float theta, int32_t branch, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_velocity(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_velocity_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_pressure(double gamma, double mach, double beta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_pressure_f32(float gamma, float mach, float beta, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_oblique_shock_regular_reflection(double gamma, double mach, double beta, int32_t branch, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_oblique_shock_regular_reflection_f32(float gamma, float mach, float beta, int32_t branch, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio(double gamma, double mach, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio_f32(float gamma, float mach, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_gamma(double gamma, double theta_v, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_gamma_f32(float gamma, float theta_v, float temperature, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_mach(double gamma, double theta_v, double total_temperature, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_mach_f32(float gamma, float theta_v, float total_temperature, float temperature, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_pressure_ratio(double gamma, double theta_v, double total_temperature, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_pressure_ratio_f32(float gamma, float theta_v, float total_temperature, float temperature, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_normal_shock(double gamma, double theta_v, double mach, double temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_normal_shock_f32(float gamma, float theta_v, float mach, float temperature, float *out, rm_comp_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif

/*
 * C99: conical shocks, shock polars, reflected shocks and a vibrating gas. Codes are those of
 * ricemath_fluid_compressible.h. Only status 0 writes to out. Angles are in radians.
 * out of several results. Cone flow: cone angle, surface Mach, p_cone/p1. Polar velocity: u/V1,
 * v/V1. Polar pressure: deflection, p2/p1. Reflection: deflection, intermediate Mach, reflected
 * wave angle, wall angle, downstream Mach, p3/p1. Vibrational shock: p, density, T ratios.
 */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_X28_H
#define RICEMATH_FLUID_COMPRESSIBLE_X28_H
#include "ricemath_fluid_compressible.h"
#ifdef __cplusplus
extern "C" {
#endif

#define RM_COMP_X28_DECLARE(T, S) \
int32_t rm_comp_conical_shock_flow_taylor_maccoll##S(T gamma, T mach, T beta, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll##S(T gamma, T mach, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll##S(T gamma, T mach, T theta, int32_t branch, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_shock_polar_velocity##S(T gamma, T mach, T beta, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_shock_polar_pressure##S(T gamma, T mach, T beta, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_oblique_shock_regular_reflection##S(T gamma, T mach, T beta, int32_t branch, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio##S(T gamma, T mach, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_gamma##S(T gamma, T theta_v, T temperature, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_isentropic_mach##S(T gamma, T theta_v, T total_temperature, T temperature, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_isentropic_pressure_ratio##S(T gamma, T theta_v, T total_temperature, T temperature, T *out, rm_comp_error_detail *detail); \
int32_t rm_comp_vibrational_normal_shock##S(T gamma, T theta_v, T mach, T temperature, T *out, rm_comp_error_detail *detail);
RM_COMP_X28_DECLARE(double, )
RM_COMP_X28_DECLARE(float, _f32)

#ifdef __cplusplus
}
#endif
#endif

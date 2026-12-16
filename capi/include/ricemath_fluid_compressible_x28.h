/*
 * C99 interface to the conical-shock, shock-polar, reflected-shock and
 * vibrational-gas functions. Status, detail and branch codes are those of
 * ricemath_fluid_compressible.h. Only status 0 writes to out. Angles are in
 * radians. theta_v (vibration temperature) has the unit of the temperatures.
 *
 * out of the functions with several results:
 *   cone flow: cone angle, surface Mach number, p_cone/p1
 *   polar velocity: u/V1, v/V1.  polar pressure: deflection, p2/p1
 *   reflection: deflection, intermediate Mach number, reflected wave angle,
 *               wall angle, downstream Mach number, p3/p1
 *   vibrational normal shock: pressure, density and temperature ratio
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

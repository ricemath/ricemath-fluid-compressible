/*
 * Uncertain calls of the X28 functions (conical shock, shock polar, regular reflection, end wall,
 * vibrational gas). Each function F has F_u, F_f32_u, F_propagate and F_f32_propagate. Rules of
 * ricemath_fluid_compressible_uncertain_calls.h apply: measured inputs in plain order, a branch code
 * as a plain int32_t at its plain position, the error detail last, a failed call keeps every output
 * unchanged, a near_limit note is in out[k].note with status 0.
 *
 * Scalar functions (max cone angle, wave angle, end wall, vibrational gamma, isentropic Mach and
 * pressure ratio): out is one rm_measured_out; propagate has out_grad (N numbers or NULL).
 * Record functions (cone flow, polar velocity, polar pressure, regular reflection, vibrational shock):
 * out is K rm_measured_out in the order of the plain results (see ricemath_fluid_compressible_x28.h).
 * An output without a correct deviation is NaN, NaN with note kind 2 (unavailable) and status 0.
 * propagate: out_grad is K by N row-major (gradient of output k by input i) or NULL; out_cov is the
 * K by K row-major covariance, sum over i, j of g[a][i] g[b][j] u[i] u[j] r[i][j], or NULL.
 */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_UNCERTAIN_X28_H
#define RICEMATH_FLUID_COMPRESSIBLE_UNCERTAIN_X28_H

#include "ricemath_fluid_compressible_uncertain_calls.h"

#ifdef __cplusplus
extern "C" {
#endif
int32_t rm_comp_conical_shock_flow_taylor_maccoll_u(rm_measured gamma, rm_measured mach, rm_measured beta, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_flow_taylor_maccoll_f32_u(rm_measured_f32 gamma, rm_measured_f32 mach, rm_measured_f32 beta, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_flow_taylor_maccoll_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, double *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_flow_taylor_maccoll_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, float *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll_u(rm_measured gamma, rm_measured mach, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_u(rm_measured_f32 gamma, rm_measured_f32 mach, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll_u(rm_measured gamma, rm_measured mach, rm_measured theta, int32_t branch, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_u(rm_measured_f32 gamma, rm_measured_f32 mach, rm_measured_f32 theta, int32_t branch, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate(const double *values, const double *std_devs, const double *correlation, int32_t branch, rm_measured_out *out, double *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_propagate(const float *values, const float *std_devs, const float *correlation, int32_t branch, rm_measured_out_f32 *out, float *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_velocity_u(rm_measured gamma, rm_measured mach, rm_measured beta, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_velocity_f32_u(rm_measured_f32 gamma, rm_measured_f32 mach, rm_measured_f32 beta, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_velocity_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, double *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_velocity_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, float *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_pressure_u(rm_measured gamma, rm_measured mach, rm_measured beta, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_pressure_f32_u(rm_measured_f32 gamma, rm_measured_f32 mach, rm_measured_f32 beta, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_pressure_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, double *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_shock_polar_pressure_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, float *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_oblique_shock_regular_reflection_u(rm_measured gamma, rm_measured mach, rm_measured beta, int32_t branch, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_oblique_shock_regular_reflection_f32_u(rm_measured_f32 gamma, rm_measured_f32 mach, rm_measured_f32 beta, int32_t branch, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_oblique_shock_regular_reflection_propagate(const double *values, const double *std_devs, const double *correlation, int32_t branch, rm_measured_out *out, double *out_grad, double *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_oblique_shock_regular_reflection_f32_propagate(const float *values, const float *std_devs, const float *correlation, int32_t branch, rm_measured_out_f32 *out, float *out_grad, float *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio_u(rm_measured gamma, rm_measured mach, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio_f32_u(rm_measured_f32 gamma, rm_measured_f32 mach, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_end_wall_reflected_shock_pressure_ratio_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_gamma_u(rm_measured gamma, rm_measured theta_v, rm_measured temperature, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_gamma_f32_u(rm_measured_f32 gamma, rm_measured_f32 theta_v, rm_measured_f32 temperature, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_gamma_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_gamma_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_mach_u(rm_measured gamma, rm_measured theta_v, rm_measured total_temperature, rm_measured temperature, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_mach_f32_u(rm_measured_f32 gamma, rm_measured_f32 theta_v, rm_measured_f32 total_temperature, rm_measured_f32 temperature, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_mach_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_mach_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_pressure_ratio_u(rm_measured gamma, rm_measured theta_v, rm_measured total_temperature, rm_measured temperature, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_pressure_ratio_f32_u(rm_measured_f32 gamma, rm_measured_f32 theta_v, rm_measured_f32 total_temperature, rm_measured_f32 temperature, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_pressure_ratio_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_isentropic_pressure_ratio_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_normal_shock_u(rm_measured gamma, rm_measured theta_v, rm_measured mach, rm_measured temperature, rm_measured_out *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_normal_shock_f32_u(rm_measured_f32 gamma, rm_measured_f32 theta_v, rm_measured_f32 mach, rm_measured_f32 temperature, rm_measured_out_f32 *out, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_normal_shock_propagate(const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, double *out_cov, rm_comp_error_detail *detail);
int32_t rm_comp_vibrational_normal_shock_f32_propagate(const float *values, const float *std_devs, const float *correlation, rm_measured_out_f32 *out, float *out_grad, float *out_cov, rm_comp_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif

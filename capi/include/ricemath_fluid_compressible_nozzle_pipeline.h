/*
 * C99 nozzle flow, compressor work and pipeline formulas. Codes: ricemath_fluid_compressible.h.
 * Only status 0 writes to out. SI units: Pa, K, m, kg, s. Results in out:
 * discharge_mass_flow: mdot, choked (1 or 0). pressure_ratios: r1, r2, r3.
 * shock_location: shock Mach, shock area ratio, exit Mach, total pressure ratio.
 * nozzle_regime writes an int32: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.
 * Pipeline formula codes: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant,
 * 5 Fritzsche, 6 Muller, 7 IGT. pipeline_flow_all writes 8 flows in that order.
 * The input struct has the fields of the Rust PipelineInput, in this order. */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_NOZZLE_PIPELINE_H
#define RICEMATH_FLUID_COMPRESSIBLE_NOZZLE_PIPELINE_H
#include "ricemath_fluid_compressible.h"
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { double sg; double t_avg; double length; double diameter; double p1; double p2; double z_avg; double efficiency; double viscosity; double t_std; double p_std; } rm_comp_pipeline_input;
typedef struct { float sg; float t_avg; float length; float diameter; float p1; float p2; float z_avg; float efficiency; float viscosity; float t_std; float p_std; } rm_comp_pipeline_input_f32;

int32_t rm_comp_nozzle_mass_flow_parameter(double mach, double k, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_mass_flow_parameter_f32(float mach, float k, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_choked_flow_parameter(double k, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_choked_flow_parameter_f32(float k, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_mass_flow(double area, double mach, double p0, double t0, double k, double r, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_mass_flow_f32(float area, float mach, float p0, float t0, float k, float r, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_choked_mass_flow(double throat_area, double p0, double t0, double k, double r, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_choked_mass_flow_f32(float throat_area, float p0, float t0, float k, float r, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_throat_area_for_mass_flow(double mdot, double p0, double t0, double k, double r, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_throat_area_for_mass_flow_f32(float mdot, float p0, float t0, float k, float r, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_critical_pressure_ratio(double k, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_critical_pressure_ratio_f32(float k, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_thrust_coefficient(double area_ratio, double ambient_pressure_ratio, double k, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_thrust_coefficient_f32(float area_ratio, float ambient_pressure_ratio, float k, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_thrust(double throat_area, double p0, double coefficient, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_thrust_f32(float throat_area, float p0, float coefficient, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_characteristic_velocity(double t0, double k, double r, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_characteristic_velocity_f32(float t0, float k, float r, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_specific_impulse(double thrust_coefficient, double characteristic_velocity, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_specific_impulse_f32(float thrust_coefficient, float characteristic_velocity, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_discharge_mass_flow(double area, double p0, double t0, double back_pressure, double k, double r, double discharge_coefficient, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_discharge_mass_flow_f32(float area, float p0, float t0, float back_pressure, float k, float r, float discharge_coefficient, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_pressure_ratios(double area_ratio, double k, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_pressure_ratios_f32(float area_ratio, float k, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_shock_location(double area_ratio, double back_pressure_ratio, double k, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_shock_location_f32(float area_ratio, float back_pressure_ratio, float k, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_work_compression(double p1, double p2, double t, double z, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_work_compression_f32(float p1, float p2, float t, float z, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_isentropic_work_compression(double t1, double k, double p1, double p2, double z, double eta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isentropic_work_compression_f32(float t1, float k, float p1, float p2, float z, float eta, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_isentropic_t_rise_compression(double t1, double p1, double p2, double k, double eta, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isentropic_t_rise_compression_f32(float t1, float p1, float p2, float k, float eta, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_polytropic_exponent(double k, double eta_p, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_polytropic_exponent_f32(float k, float eta_p, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_polytropic_efficiency_from_exponent(double k, double n, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_polytropic_efficiency_from_exponent_f32(float k, float n, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_isentropic_efficiency_from_polytropic(double pressure_ratio, double k, double eta_p, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isentropic_efficiency_from_polytropic_f32(float pressure_ratio, float k, float eta_p, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_polytropic_efficiency_from_isentropic(double pressure_ratio, double k, double eta_s, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_polytropic_efficiency_from_isentropic_f32(float pressure_ratio, float k, float eta_s, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_compression_power(double work_per_mol, double molar_flow, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_compression_power_f32(float work_per_mol, float molar_flow, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_compression_power_mass(double work_per_mol, double molar_mass, double mass_flow, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_compression_power_mass_f32(float work_per_mol, float molar_mass, float mass_flow, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_regime(double area_ratio, double back_pressure_ratio, double k, int32_t *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_flow(int32_t formula, const rm_comp_pipeline_input *input, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_flow_all(const rm_comp_pipeline_input *input, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_inlet_pressure(int32_t formula, const rm_comp_pipeline_input *input, double q, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_outlet_pressure(int32_t formula, const rm_comp_pipeline_input *input, double q, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_length(int32_t formula, const rm_comp_pipeline_input *input, double q, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_diameter(int32_t formula, const rm_comp_pipeline_input *input, double q, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_nozzle_regime_f32(float area_ratio, float back_pressure_ratio, float k, int32_t *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_flow_f32(int32_t formula, const rm_comp_pipeline_input_f32 *input, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_flow_all_f32(const rm_comp_pipeline_input_f32 *input, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_inlet_pressure_f32(int32_t formula, const rm_comp_pipeline_input_f32 *input, float q, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_outlet_pressure_f32(int32_t formula, const rm_comp_pipeline_input_f32 *input, float q, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_length_f32(int32_t formula, const rm_comp_pipeline_input_f32 *input, float q, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_pipeline_diameter_f32(int32_t formula, const rm_comp_pipeline_input_f32 *input, float q, float *out, rm_comp_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif

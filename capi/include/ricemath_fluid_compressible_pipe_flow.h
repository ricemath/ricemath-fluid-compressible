/*
 * C99 pipe flow with friction. Codes: ricemath_fluid_compressible.h. Only status 0 writes to out.
 * SI units: Pa, K, J/(kg K), m, kg/(m^2 s), kg/s. The friction factor is the Darcy factor; loss = f L / D.
 * out. Choke pressure ratio: 1 value. Isothermal flux: mass flux, outlet pressure, choked (0 or 1).
 * Outlet or inlet pressure: 1 value. Adiabatic flux: mass flux, Mach 1, Mach 2, T2, outlet pressure,
 * choked (0 or 1). Volume flow at reference state: 1 value. out holds up to 6 values. */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_PIPE_FLOW_H
#define RICEMATH_FLUID_COMPRESSIBLE_PIPE_FLOW_H
#include "ricemath_fluid_compressible.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Explicit prototypes, so that a plain-text reader of this header (tools/check_c_exports.py)
 * lists every exported name. */
int32_t rm_comp_isothermal_choke_pressure_ratio(double loss, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_mass_flux(double p1, double p2, double temperature, double gas_constant, double friction_factor, double length, double diameter, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_outlet_pressure(double p1, double mass_flux, double temperature, double gas_constant, double friction_factor, double length, double diameter, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_inlet_pressure(double p2, double mass_flux, double temperature, double gas_constant, double friction_factor, double length, double diameter, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_adiabatic_mass_flux(double gamma, double p1, double t1, double p2, double gas_constant, double loss, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_volumetric_flow_at_reference(double mass_flow, double gas_constant, double reference_pressure, double reference_temperature, double *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_choke_pressure_ratio_f32(float loss, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_mass_flux_f32(float p1, float p2, float temperature, float gas_constant, float friction_factor, float length, float diameter, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_outlet_pressure_f32(float p1, float mass_flux, float temperature, float gas_constant, float friction_factor, float length, float diameter, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_isothermal_inlet_pressure_f32(float p2, float mass_flux, float temperature, float gas_constant, float friction_factor, float length, float diameter, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_adiabatic_mass_flux_f32(float gamma, float p1, float t1, float p2, float gas_constant, float loss, float *out, rm_comp_error_detail *detail);
int32_t rm_comp_volumetric_flow_at_reference_f32(float mass_flow, float gas_constant, float reference_pressure, float reference_temperature, float *out, rm_comp_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif

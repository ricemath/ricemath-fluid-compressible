/* Made by r/tools/generate.py. Do not edit. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_fluid_compressible_x28.h"
#include "ricemath_fluid_compressible_pipe_flow.h"
#include "ricemath_fluid_compressible_uncertain_calls.h"

/* list(value, code, argument position, kind name, reason) */
static SEXP answer(double value, int32_t code, const rm_comp_error_detail *detail) {
  char reason[sizeof detail->reason + 1];
  SEXP list = PROTECT(Rf_allocVector(VECSXP, 5));
  memcpy(reason, detail->reason, sizeof detail->reason);
  reason[sizeof detail->reason] = '\0';
  SET_VECTOR_ELT(list, 0, Rf_ScalarReal(code == RM_COMP_OK ? value : NA_REAL));
  SET_VECTOR_ELT(list, 1, Rf_ScalarInteger(rm_comp_error_kind(code)));
  SET_VECTOR_ELT(list, 2, Rf_ScalarInteger((code >> 8) - 1));
  SET_VECTOR_ELT(list, 3, Rf_mkString(rm_comp_error_kind_name(code)));
  SET_VECTOR_ELT(list, 4, Rf_mkString(reason));
  UNPROTECT(1);
  return list;
}

/* list(values, kind, position, kind name, reason) for a result of n numbers */
static SEXP answer_x(const void *values, int n, int32_t code, const rm_comp_error_detail *detail,
                     int single) {
  SEXP list = PROTECT(answer(0.0, code, detail));
  SEXP vector = PROTECT(Rf_allocVector(REALSXP, n));
  for (int i = 0; i < n; i++)
    REAL(vector)[i] = code != RM_COMP_OK ? NA_REAL
                      : single ? (double)((const float *)values)[i] : ((const double *)values)[i];
  SET_VECTOR_ELT(list, 0, vector);
  UNPROTECT(2);
  return list;
}

/* list(value, kind, position, kind name, reason, note, note text, gradient, std_dev, field) */
static SEXP answer_u(double value, double std_dev, int32_t note, int32_t code,
                     const rm_comp_error_detail *detail, const double *grad, int n) {
  char reason[sizeof detail->reason + 1];
  char field[sizeof detail->field + 1];
  int32_t kind = rm_comp_error_kind(code);
  SEXP list = PROTECT(Rf_allocVector(VECSXP, 10));
  SEXP gradient = PROTECT(Rf_allocVector(REALSXP, n));
  memcpy(reason, detail->reason, sizeof detail->reason);
  reason[sizeof detail->reason] = '\0';
  memcpy(field, detail->field, sizeof detail->field);
  field[sizeof detail->field] = '\0';
  for (int i = 0; i < n; i++) REAL(gradient)[i] = grad[i];
  SET_VECTOR_ELT(list, 0, Rf_ScalarReal(code == RM_COMP_OK ? value : NA_REAL));
  SET_VECTOR_ELT(list, 1, Rf_ScalarInteger(kind));
  SET_VECTOR_ELT(list, 2, Rf_ScalarInteger((code >> 8) - 1));
  SET_VECTOR_ELT(list, 3, Rf_mkString(kind >= 7 ? rm_fluid_compressible_u_status_name(code)
                                                : rm_comp_error_kind_name(code)));
  SET_VECTOR_ELT(list, 4, Rf_mkString(reason));
  SET_VECTOR_ELT(list, 5, Rf_ScalarInteger(note));
  SET_VECTOR_ELT(list, 6, Rf_mkString(note ? rm_fluid_compressible_note_text(note) : ""));
  SET_VECTOR_ELT(list, 7, gradient);
  SET_VECTOR_ELT(list, 8, Rf_ScalarReal(std_dev));
  SET_VECTOR_ELT(list, 9, Rf_mkString(field));
  UNPROTECT(2);
  return list;
}

static SEXP r_isentropic_temperature_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_temperature_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_pressure_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_density_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_density_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_density_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_density_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_density_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_density_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_density_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_density_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_area_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_area_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_area_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_area_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_area_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_area_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_area_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_area_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_temperature_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_temperature_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_pressure_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_pressure_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_density_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_density_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_density_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_density_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_density_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_density_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_density_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_density_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_area_ratio(SEXP gamma, SEXP ratio, SEXP regime) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_area_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_area_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_area_ratio_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_isentropic_mach_from_area_ratio_f32(SEXP gamma, SEXP ratio, SEXP regime) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isentropic_mach_from_area_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_isentropic_mach_from_area_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_isentropic_mach_from_area_ratio_f32_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_pressure_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_density_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_density_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_density_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_density_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_density_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_density_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_density_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_density_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_temperature_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_temperature_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_total_pressure_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_total_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_total_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_total_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_total_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_total_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_total_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_total_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_pitot_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_pitot_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_pitot_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_pitot_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_pitot_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_pitot_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_pitot_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_pitot_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_deflection(SEXP gamma, SEXP mach, SEXP beta) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_deflection((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(beta), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_deflection_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_deflection_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_oblique_shock_deflection_f32(SEXP gamma, SEXP mach, SEXP beta) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_deflection_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(beta), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_deflection_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_deflection_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_oblique_shock_downstream_mach(SEXP gamma, SEXP mach, SEXP beta) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_downstream_mach((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(beta), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_downstream_mach_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_downstream_mach_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_oblique_shock_downstream_mach_f32(SEXP gamma, SEXP mach, SEXP beta) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_downstream_mach_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(beta), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_downstream_mach_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_downstream_mach_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_oblique_shock_max_deflection(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_max_deflection((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_max_deflection_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_max_deflection_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_max_deflection_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_max_deflection_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_max_deflection_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_max_deflection_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_max_deflection_wave_angle(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_max_deflection_wave_angle((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_max_deflection_wave_angle_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_max_deflection_wave_angle_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_max_deflection_wave_angle_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_max_deflection_wave_angle_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_max_deflection_wave_angle_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_max_deflection_wave_angle_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_sonic_wave_angle(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_sonic_wave_angle((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_sonic_wave_angle_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_sonic_wave_angle_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_sonic_wave_angle_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_sonic_wave_angle_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_sonic_wave_angle_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_sonic_wave_angle_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_sonic_deflection(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_sonic_deflection((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_sonic_deflection_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_sonic_deflection_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_sonic_deflection_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_sonic_deflection_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_sonic_deflection_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_sonic_deflection_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_prandtl_meyer_angle(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_prandtl_meyer_angle((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_prandtl_meyer_angle_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_prandtl_meyer_angle_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_prandtl_meyer_angle_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_prandtl_meyer_angle_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_prandtl_meyer_angle_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_prandtl_meyer_angle_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_prandtl_meyer_max_angle(SEXP gamma) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_prandtl_meyer_max_angle((double)Rf_asReal(gamma), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_prandtl_meyer_max_angle_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[1], s[1], r[1], g[1];
  double wide[1];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 1;
  for (int i = 0; i < 1; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 1; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_prandtl_meyer_max_angle_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 1; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 1);
}

static SEXP r_prandtl_meyer_max_angle_f32(SEXP gamma) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_prandtl_meyer_max_angle_f32((float)Rf_asReal(gamma), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_prandtl_meyer_max_angle_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[1], s[1], r[1], g[1];
  double wide[1];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 1;
  for (int i = 0; i < 1; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 1; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_prandtl_meyer_max_angle_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 1; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 1);
}

static SEXP r_prandtl_meyer_mach(SEXP gamma, SEXP nu) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_prandtl_meyer_mach((double)Rf_asReal(gamma), (double)Rf_asReal(nu), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_prandtl_meyer_mach_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_prandtl_meyer_mach_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_prandtl_meyer_mach_f32(SEXP gamma, SEXP nu) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_prandtl_meyer_mach_f32((float)Rf_asReal(gamma), (float)Rf_asReal(nu), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_prandtl_meyer_mach_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_prandtl_meyer_mach_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_expansion_fan_mach(SEXP gamma, SEXP mach, SEXP turn) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_expansion_fan_mach((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(turn), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_expansion_fan_mach_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_expansion_fan_mach_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_expansion_fan_mach_f32(SEXP gamma, SEXP mach, SEXP turn) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_expansion_fan_mach_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(turn), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_expansion_fan_mach_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_expansion_fan_mach_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_mach_angle(SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_mach_angle((double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_mach_angle_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[1], s[1], r[1], g[1];
  double wide[1];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 1;
  for (int i = 0; i < 1; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 1; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_mach_angle_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 1; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 1);
}

static SEXP r_mach_angle_f32(SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_mach_angle_f32((float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_mach_angle_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[1], s[1], r[1], g[1];
  double wide[1];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 1;
  for (int i = 0; i < 1; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 1; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_mach_angle_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 1; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 1);
}

static SEXP r_fanno_temperature_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_temperature_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_pressure_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_density_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_density_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_density_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_density_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_density_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_density_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_density_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_density_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_velocity_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_velocity_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_velocity_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_velocity_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_velocity_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_velocity_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_velocity_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_velocity_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_total_pressure_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_total_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_total_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_total_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_total_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_total_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_total_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_total_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_friction_parameter(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_friction_parameter((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_friction_parameter_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_friction_parameter_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_friction_parameter_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_friction_parameter_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_friction_parameter_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_friction_parameter_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_pressure_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_temperature_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_temperature_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_density_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_density_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_density_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_density_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_density_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_density_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_density_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_density_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_velocity_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_velocity_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_velocity_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_velocity_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_velocity_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_velocity_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_velocity_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_velocity_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_total_temperature_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_total_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_total_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_total_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_total_temperature_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_total_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_total_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_total_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_total_pressure_ratio(SEXP gamma, SEXP mach) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_total_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_total_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_total_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_total_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_total_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_total_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_total_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_pressure_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_pressure_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_density_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_density_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_density_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_density_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_density_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_density_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_density_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_density_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_temperature_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_temperature_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_total_pressure_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_total_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_total_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_total_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_total_pressure_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_total_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_total_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_total_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_downstream_mach(SEXP gamma, SEXP mach2) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_downstream_mach((double)Rf_asReal(gamma), (double)Rf_asReal(mach2), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_downstream_mach_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_downstream_mach_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_normal_shock_mach_from_downstream_mach_f32(SEXP gamma, SEXP mach2) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_normal_shock_mach_from_downstream_mach_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach2), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_normal_shock_mach_from_downstream_mach_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_normal_shock_mach_from_downstream_mach_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_temperature_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_temperature_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_temperature_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_pressure_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_pressure_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_mach_from_pressure_ratio(SEXP gamma, SEXP ratio) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_mach_from_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_mach_from_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_mach_from_pressure_ratio_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_mach_from_pressure_ratio_f32(SEXP gamma, SEXP ratio) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_mach_from_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_mach_from_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_mach_from_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_friction_parameter(SEXP gamma, SEXP value, SEXP regime) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_friction_parameter((double)Rf_asReal(gamma), (double)Rf_asReal(value), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_friction_parameter_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_friction_parameter_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_friction_parameter_f32(SEXP gamma, SEXP value, SEXP regime) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_friction_parameter_f32((float)Rf_asReal(gamma), (float)Rf_asReal(value), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_friction_parameter_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_friction_parameter_f32_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_total_pressure_ratio(SEXP gamma, SEXP ratio, SEXP regime) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_total_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_total_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_total_pressure_ratio_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_fanno_mach_from_total_pressure_ratio_f32(SEXP gamma, SEXP ratio, SEXP regime) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_fanno_mach_from_total_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_fanno_mach_from_total_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_fanno_mach_from_total_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_mach_from_total_temperature_ratio(SEXP gamma, SEXP ratio, SEXP regime) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_mach_from_total_temperature_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_mach_from_total_temperature_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_mach_from_total_temperature_ratio_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_mach_from_total_temperature_ratio_f32(SEXP gamma, SEXP ratio, SEXP regime) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_mach_from_total_temperature_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_mach_from_total_temperature_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_mach_from_total_temperature_ratio_f32_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_mach_from_total_pressure_ratio(SEXP gamma, SEXP ratio, SEXP regime) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_mach_from_total_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_mach_from_total_pressure_ratio_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  double v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_mach_from_total_pressure_ratio_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_rayleigh_mach_from_total_pressure_ratio_f32(SEXP gamma, SEXP ratio, SEXP regime) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_rayleigh_mach_from_total_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(ratio), (int32_t)Rf_asInteger(regime), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_rayleigh_mach_from_total_pressure_ratio_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP regime) {
  float v[2], s[2], r[4], g[2];
  double wide[2];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 4;
  for (int i = 0; i < 2; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 4; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_rayleigh_mach_from_total_pressure_ratio_f32_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(regime), &out, g, &detail);
  for (int i = 0; i < 2; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 2);
}

static SEXP r_oblique_shock_wave_angle(SEXP gamma, SEXP mach, SEXP theta, SEXP branch) {
  double out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_wave_angle((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(theta), (int32_t)Rf_asInteger(branch), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_wave_angle_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP branch) {
  double v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (double)REAL(values)[i];
    s[i] = (double)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (double)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_wave_angle_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(branch), &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_oblique_shock_wave_angle_f32(SEXP gamma, SEXP mach, SEXP theta, SEXP branch) {
  float out = 0;
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_wave_angle_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(theta), (int32_t)Rf_asInteger(branch), &out, &detail);
  return answer((double)out, code, &detail);
}

static SEXP r_oblique_shock_wave_angle_f32_propagate(SEXP values, SEXP std_devs, SEXP correlation, SEXP branch) {
  float v[3], s[3], r[9], g[3];
  double wide[3];
  rm_measured_out_f32 out;
  rm_comp_error_detail detail;
  int use_r = Rf_length(correlation) == 9;
  for (int i = 0; i < 3; i++) {
    v[i] = (float)REAL(values)[i];
    s[i] = (float)REAL(std_devs)[i];
    g[i] = 0;
  }
  for (int i = 0; i < 9; i++) r[i] = use_r ? (float)REAL(correlation)[i] : 0;
  memset(&detail, 0, sizeof detail);
  memset(&out, 0, sizeof out);
  int32_t code = rm_comp_oblique_shock_wave_angle_f32_propagate(v, s, use_r ? r : NULL, (int32_t)Rf_asInteger(branch), &out, g, &detail);
  for (int i = 0; i < 3; i++) wide[i] = (double)g[i];
  return answer_u((double)out.value, (double)out.std_dev, out.note, code, &detail, wide, 3);
}

static SEXP r_conical_shock_flow_taylor_maccoll(SEXP gamma, SEXP mach, SEXP beta) {
  double out[3] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_conical_shock_flow_taylor_maccoll((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(beta), out, &detail);
  return answer_x(out, 3, code, &detail, 0);
}

static SEXP r_conical_shock_flow_taylor_maccoll_f32(SEXP gamma, SEXP mach, SEXP beta) {
  float out[3] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_conical_shock_flow_taylor_maccoll_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(beta), out, &detail);
  return answer_x(out, 3, code, &detail, 1);
}

static SEXP r_conical_shock_max_cone_angle_taylor_maccoll(SEXP gamma, SEXP mach) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_conical_shock_max_cone_angle_taylor_maccoll((double)Rf_asReal(gamma), (double)Rf_asReal(mach), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_conical_shock_max_cone_angle_taylor_maccoll_f32(SEXP gamma, SEXP mach) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_conical_shock_wave_angle_taylor_maccoll(SEXP gamma, SEXP mach, SEXP theta, SEXP branch) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_conical_shock_wave_angle_taylor_maccoll((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(theta), (int32_t)Rf_asInteger(branch), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_conical_shock_wave_angle_taylor_maccoll_f32(SEXP gamma, SEXP mach, SEXP theta, SEXP branch) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_conical_shock_wave_angle_taylor_maccoll_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(theta), (int32_t)Rf_asInteger(branch), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_shock_polar_velocity(SEXP gamma, SEXP mach, SEXP beta) {
  double out[2] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_shock_polar_velocity((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(beta), out, &detail);
  return answer_x(out, 2, code, &detail, 0);
}

static SEXP r_shock_polar_velocity_f32(SEXP gamma, SEXP mach, SEXP beta) {
  float out[2] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_shock_polar_velocity_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(beta), out, &detail);
  return answer_x(out, 2, code, &detail, 1);
}

static SEXP r_shock_polar_pressure(SEXP gamma, SEXP mach, SEXP beta) {
  double out[2] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_shock_polar_pressure((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(beta), out, &detail);
  return answer_x(out, 2, code, &detail, 0);
}

static SEXP r_shock_polar_pressure_f32(SEXP gamma, SEXP mach, SEXP beta) {
  float out[2] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_shock_polar_pressure_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(beta), out, &detail);
  return answer_x(out, 2, code, &detail, 1);
}

static SEXP r_oblique_shock_regular_reflection(SEXP gamma, SEXP mach, SEXP beta, SEXP branch) {
  double out[6] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_regular_reflection((double)Rf_asReal(gamma), (double)Rf_asReal(mach), (double)Rf_asReal(beta), (int32_t)Rf_asInteger(branch), out, &detail);
  return answer_x(out, 6, code, &detail, 0);
}

static SEXP r_oblique_shock_regular_reflection_f32(SEXP gamma, SEXP mach, SEXP beta, SEXP branch) {
  float out[6] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_oblique_shock_regular_reflection_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), (float)Rf_asReal(beta), (int32_t)Rf_asInteger(branch), out, &detail);
  return answer_x(out, 6, code, &detail, 1);
}

static SEXP r_end_wall_reflected_shock_pressure_ratio(SEXP gamma, SEXP mach) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_end_wall_reflected_shock_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(mach), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_end_wall_reflected_shock_pressure_ratio_f32(SEXP gamma, SEXP mach) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_end_wall_reflected_shock_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(mach), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_vibrational_gamma(SEXP gamma, SEXP theta_v, SEXP temperature) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_gamma((double)Rf_asReal(gamma), (double)Rf_asReal(theta_v), (double)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_vibrational_gamma_f32(SEXP gamma, SEXP theta_v, SEXP temperature) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_gamma_f32((float)Rf_asReal(gamma), (float)Rf_asReal(theta_v), (float)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_vibrational_isentropic_mach(SEXP gamma, SEXP theta_v, SEXP total_temperature, SEXP temperature) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_isentropic_mach((double)Rf_asReal(gamma), (double)Rf_asReal(theta_v), (double)Rf_asReal(total_temperature), (double)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_vibrational_isentropic_mach_f32(SEXP gamma, SEXP theta_v, SEXP total_temperature, SEXP temperature) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_isentropic_mach_f32((float)Rf_asReal(gamma), (float)Rf_asReal(theta_v), (float)Rf_asReal(total_temperature), (float)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_vibrational_isentropic_pressure_ratio(SEXP gamma, SEXP theta_v, SEXP total_temperature, SEXP temperature) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_isentropic_pressure_ratio((double)Rf_asReal(gamma), (double)Rf_asReal(theta_v), (double)Rf_asReal(total_temperature), (double)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_vibrational_isentropic_pressure_ratio_f32(SEXP gamma, SEXP theta_v, SEXP total_temperature, SEXP temperature) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_isentropic_pressure_ratio_f32((float)Rf_asReal(gamma), (float)Rf_asReal(theta_v), (float)Rf_asReal(total_temperature), (float)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_vibrational_normal_shock(SEXP gamma, SEXP theta_v, SEXP mach, SEXP temperature) {
  double out[3] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_normal_shock((double)Rf_asReal(gamma), (double)Rf_asReal(theta_v), (double)Rf_asReal(mach), (double)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 3, code, &detail, 0);
}

static SEXP r_vibrational_normal_shock_f32(SEXP gamma, SEXP theta_v, SEXP mach, SEXP temperature) {
  float out[3] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_vibrational_normal_shock_f32((float)Rf_asReal(gamma), (float)Rf_asReal(theta_v), (float)Rf_asReal(mach), (float)Rf_asReal(temperature), out, &detail);
  return answer_x(out, 3, code, &detail, 1);
}

static SEXP r_isothermal_choke_pressure_ratio(SEXP loss) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_choke_pressure_ratio((double)Rf_asReal(loss), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_isothermal_mass_flux(SEXP p1, SEXP p2, SEXP temperature, SEXP gas_constant, SEXP friction_factor, SEXP length, SEXP diameter) {
  double out[3] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_mass_flux((double)Rf_asReal(p1), (double)Rf_asReal(p2), (double)Rf_asReal(temperature), (double)Rf_asReal(gas_constant), (double)Rf_asReal(friction_factor), (double)Rf_asReal(length), (double)Rf_asReal(diameter), out, &detail);
  return answer_x(out, 3, code, &detail, 0);
}

static SEXP r_isothermal_outlet_pressure(SEXP p1, SEXP mass_flux, SEXP temperature, SEXP gas_constant, SEXP friction_factor, SEXP length, SEXP diameter) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_outlet_pressure((double)Rf_asReal(p1), (double)Rf_asReal(mass_flux), (double)Rf_asReal(temperature), (double)Rf_asReal(gas_constant), (double)Rf_asReal(friction_factor), (double)Rf_asReal(length), (double)Rf_asReal(diameter), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_isothermal_inlet_pressure(SEXP p2, SEXP mass_flux, SEXP temperature, SEXP gas_constant, SEXP friction_factor, SEXP length, SEXP diameter) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_inlet_pressure((double)Rf_asReal(p2), (double)Rf_asReal(mass_flux), (double)Rf_asReal(temperature), (double)Rf_asReal(gas_constant), (double)Rf_asReal(friction_factor), (double)Rf_asReal(length), (double)Rf_asReal(diameter), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_adiabatic_mass_flux(SEXP gamma, SEXP p1, SEXP t1, SEXP p2, SEXP gas_constant, SEXP loss) {
  double out[6] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_adiabatic_mass_flux((double)Rf_asReal(gamma), (double)Rf_asReal(p1), (double)Rf_asReal(t1), (double)Rf_asReal(p2), (double)Rf_asReal(gas_constant), (double)Rf_asReal(loss), out, &detail);
  return answer_x(out, 6, code, &detail, 0);
}

static SEXP r_volumetric_flow_at_reference(SEXP mass_flow, SEXP gas_constant, SEXP reference_pressure, SEXP reference_temperature) {
  double out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_volumetric_flow_at_reference((double)Rf_asReal(mass_flow), (double)Rf_asReal(gas_constant), (double)Rf_asReal(reference_pressure), (double)Rf_asReal(reference_temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 0);
}

static SEXP r_isothermal_choke_pressure_ratio_f32(SEXP loss) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_choke_pressure_ratio_f32((float)Rf_asReal(loss), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_isothermal_mass_flux_f32(SEXP p1, SEXP p2, SEXP temperature, SEXP gas_constant, SEXP friction_factor, SEXP length, SEXP diameter) {
  float out[3] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_mass_flux_f32((float)Rf_asReal(p1), (float)Rf_asReal(p2), (float)Rf_asReal(temperature), (float)Rf_asReal(gas_constant), (float)Rf_asReal(friction_factor), (float)Rf_asReal(length), (float)Rf_asReal(diameter), out, &detail);
  return answer_x(out, 3, code, &detail, 1);
}

static SEXP r_isothermal_outlet_pressure_f32(SEXP p1, SEXP mass_flux, SEXP temperature, SEXP gas_constant, SEXP friction_factor, SEXP length, SEXP diameter) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_outlet_pressure_f32((float)Rf_asReal(p1), (float)Rf_asReal(mass_flux), (float)Rf_asReal(temperature), (float)Rf_asReal(gas_constant), (float)Rf_asReal(friction_factor), (float)Rf_asReal(length), (float)Rf_asReal(diameter), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_isothermal_inlet_pressure_f32(SEXP p2, SEXP mass_flux, SEXP temperature, SEXP gas_constant, SEXP friction_factor, SEXP length, SEXP diameter) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_isothermal_inlet_pressure_f32((float)Rf_asReal(p2), (float)Rf_asReal(mass_flux), (float)Rf_asReal(temperature), (float)Rf_asReal(gas_constant), (float)Rf_asReal(friction_factor), (float)Rf_asReal(length), (float)Rf_asReal(diameter), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_adiabatic_mass_flux_f32(SEXP gamma, SEXP p1, SEXP t1, SEXP p2, SEXP gas_constant, SEXP loss) {
  float out[6] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_adiabatic_mass_flux_f32((float)Rf_asReal(gamma), (float)Rf_asReal(p1), (float)Rf_asReal(t1), (float)Rf_asReal(p2), (float)Rf_asReal(gas_constant), (float)Rf_asReal(loss), out, &detail);
  return answer_x(out, 6, code, &detail, 1);
}

static SEXP r_volumetric_flow_at_reference_f32(SEXP mass_flow, SEXP gas_constant, SEXP reference_pressure, SEXP reference_temperature) {
  float out[1] = {0};
  rm_comp_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t code = rm_comp_volumetric_flow_at_reference_f32((float)Rf_asReal(mass_flow), (float)Rf_asReal(gas_constant), (float)Rf_asReal(reference_pressure), (float)Rf_asReal(reference_temperature), out, &detail);
  return answer_x(out, 1, code, &detail, 1);
}

static SEXP r_version(void) { return Rf_mkString(rm_comp_version()); }
static SEXP r_error_kind(SEXP code) { return Rf_ScalarInteger(rm_comp_error_kind(Rf_asInteger(code))); }
static SEXP r_error_kind_name(SEXP code) { return Rf_mkString(rm_comp_error_kind_name(Rf_asInteger(code))); }
static SEXP r_status_name(SEXP status) { return Rf_mkString(rm_comp_status_name(Rf_asInteger(status))); }

static const R_CallMethodDef calls[] = {
  {"r_isentropic_temperature_ratio", (DL_FUNC)&r_isentropic_temperature_ratio, 2},
  {"r_isentropic_temperature_ratio_propagate", (DL_FUNC)&r_isentropic_temperature_ratio_propagate, 3},
  {"r_isentropic_temperature_ratio_f32", (DL_FUNC)&r_isentropic_temperature_ratio_f32, 2},
  {"r_isentropic_temperature_ratio_f32_propagate", (DL_FUNC)&r_isentropic_temperature_ratio_f32_propagate, 3},
  {"r_isentropic_pressure_ratio", (DL_FUNC)&r_isentropic_pressure_ratio, 2},
  {"r_isentropic_pressure_ratio_propagate", (DL_FUNC)&r_isentropic_pressure_ratio_propagate, 3},
  {"r_isentropic_pressure_ratio_f32", (DL_FUNC)&r_isentropic_pressure_ratio_f32, 2},
  {"r_isentropic_pressure_ratio_f32_propagate", (DL_FUNC)&r_isentropic_pressure_ratio_f32_propagate, 3},
  {"r_isentropic_density_ratio", (DL_FUNC)&r_isentropic_density_ratio, 2},
  {"r_isentropic_density_ratio_propagate", (DL_FUNC)&r_isentropic_density_ratio_propagate, 3},
  {"r_isentropic_density_ratio_f32", (DL_FUNC)&r_isentropic_density_ratio_f32, 2},
  {"r_isentropic_density_ratio_f32_propagate", (DL_FUNC)&r_isentropic_density_ratio_f32_propagate, 3},
  {"r_isentropic_area_ratio", (DL_FUNC)&r_isentropic_area_ratio, 2},
  {"r_isentropic_area_ratio_propagate", (DL_FUNC)&r_isentropic_area_ratio_propagate, 3},
  {"r_isentropic_area_ratio_f32", (DL_FUNC)&r_isentropic_area_ratio_f32, 2},
  {"r_isentropic_area_ratio_f32_propagate", (DL_FUNC)&r_isentropic_area_ratio_f32_propagate, 3},
  {"r_isentropic_mach_from_temperature_ratio", (DL_FUNC)&r_isentropic_mach_from_temperature_ratio, 2},
  {"r_isentropic_mach_from_temperature_ratio_propagate", (DL_FUNC)&r_isentropic_mach_from_temperature_ratio_propagate, 3},
  {"r_isentropic_mach_from_temperature_ratio_f32", (DL_FUNC)&r_isentropic_mach_from_temperature_ratio_f32, 2},
  {"r_isentropic_mach_from_temperature_ratio_f32_propagate", (DL_FUNC)&r_isentropic_mach_from_temperature_ratio_f32_propagate, 3},
  {"r_isentropic_mach_from_pressure_ratio", (DL_FUNC)&r_isentropic_mach_from_pressure_ratio, 2},
  {"r_isentropic_mach_from_pressure_ratio_propagate", (DL_FUNC)&r_isentropic_mach_from_pressure_ratio_propagate, 3},
  {"r_isentropic_mach_from_pressure_ratio_f32", (DL_FUNC)&r_isentropic_mach_from_pressure_ratio_f32, 2},
  {"r_isentropic_mach_from_pressure_ratio_f32_propagate", (DL_FUNC)&r_isentropic_mach_from_pressure_ratio_f32_propagate, 3},
  {"r_isentropic_mach_from_density_ratio", (DL_FUNC)&r_isentropic_mach_from_density_ratio, 2},
  {"r_isentropic_mach_from_density_ratio_propagate", (DL_FUNC)&r_isentropic_mach_from_density_ratio_propagate, 3},
  {"r_isentropic_mach_from_density_ratio_f32", (DL_FUNC)&r_isentropic_mach_from_density_ratio_f32, 2},
  {"r_isentropic_mach_from_density_ratio_f32_propagate", (DL_FUNC)&r_isentropic_mach_from_density_ratio_f32_propagate, 3},
  {"r_isentropic_mach_from_area_ratio", (DL_FUNC)&r_isentropic_mach_from_area_ratio, 3},
  {"r_isentropic_mach_from_area_ratio_propagate", (DL_FUNC)&r_isentropic_mach_from_area_ratio_propagate, 4},
  {"r_isentropic_mach_from_area_ratio_f32", (DL_FUNC)&r_isentropic_mach_from_area_ratio_f32, 3},
  {"r_isentropic_mach_from_area_ratio_f32_propagate", (DL_FUNC)&r_isentropic_mach_from_area_ratio_f32_propagate, 4},
  {"r_normal_shock_mach", (DL_FUNC)&r_normal_shock_mach, 2},
  {"r_normal_shock_mach_propagate", (DL_FUNC)&r_normal_shock_mach_propagate, 3},
  {"r_normal_shock_mach_f32", (DL_FUNC)&r_normal_shock_mach_f32, 2},
  {"r_normal_shock_mach_f32_propagate", (DL_FUNC)&r_normal_shock_mach_f32_propagate, 3},
  {"r_normal_shock_pressure_ratio", (DL_FUNC)&r_normal_shock_pressure_ratio, 2},
  {"r_normal_shock_pressure_ratio_propagate", (DL_FUNC)&r_normal_shock_pressure_ratio_propagate, 3},
  {"r_normal_shock_pressure_ratio_f32", (DL_FUNC)&r_normal_shock_pressure_ratio_f32, 2},
  {"r_normal_shock_pressure_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_pressure_ratio_f32_propagate, 3},
  {"r_normal_shock_density_ratio", (DL_FUNC)&r_normal_shock_density_ratio, 2},
  {"r_normal_shock_density_ratio_propagate", (DL_FUNC)&r_normal_shock_density_ratio_propagate, 3},
  {"r_normal_shock_density_ratio_f32", (DL_FUNC)&r_normal_shock_density_ratio_f32, 2},
  {"r_normal_shock_density_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_density_ratio_f32_propagate, 3},
  {"r_normal_shock_temperature_ratio", (DL_FUNC)&r_normal_shock_temperature_ratio, 2},
  {"r_normal_shock_temperature_ratio_propagate", (DL_FUNC)&r_normal_shock_temperature_ratio_propagate, 3},
  {"r_normal_shock_temperature_ratio_f32", (DL_FUNC)&r_normal_shock_temperature_ratio_f32, 2},
  {"r_normal_shock_temperature_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_temperature_ratio_f32_propagate, 3},
  {"r_normal_shock_total_pressure_ratio", (DL_FUNC)&r_normal_shock_total_pressure_ratio, 2},
  {"r_normal_shock_total_pressure_ratio_propagate", (DL_FUNC)&r_normal_shock_total_pressure_ratio_propagate, 3},
  {"r_normal_shock_total_pressure_ratio_f32", (DL_FUNC)&r_normal_shock_total_pressure_ratio_f32, 2},
  {"r_normal_shock_total_pressure_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_total_pressure_ratio_f32_propagate, 3},
  {"r_normal_shock_pitot_ratio", (DL_FUNC)&r_normal_shock_pitot_ratio, 2},
  {"r_normal_shock_pitot_ratio_propagate", (DL_FUNC)&r_normal_shock_pitot_ratio_propagate, 3},
  {"r_normal_shock_pitot_ratio_f32", (DL_FUNC)&r_normal_shock_pitot_ratio_f32, 2},
  {"r_normal_shock_pitot_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_pitot_ratio_f32_propagate, 3},
  {"r_oblique_shock_deflection", (DL_FUNC)&r_oblique_shock_deflection, 3},
  {"r_oblique_shock_deflection_propagate", (DL_FUNC)&r_oblique_shock_deflection_propagate, 3},
  {"r_oblique_shock_deflection_f32", (DL_FUNC)&r_oblique_shock_deflection_f32, 3},
  {"r_oblique_shock_deflection_f32_propagate", (DL_FUNC)&r_oblique_shock_deflection_f32_propagate, 3},
  {"r_oblique_shock_downstream_mach", (DL_FUNC)&r_oblique_shock_downstream_mach, 3},
  {"r_oblique_shock_downstream_mach_propagate", (DL_FUNC)&r_oblique_shock_downstream_mach_propagate, 3},
  {"r_oblique_shock_downstream_mach_f32", (DL_FUNC)&r_oblique_shock_downstream_mach_f32, 3},
  {"r_oblique_shock_downstream_mach_f32_propagate", (DL_FUNC)&r_oblique_shock_downstream_mach_f32_propagate, 3},
  {"r_oblique_shock_max_deflection", (DL_FUNC)&r_oblique_shock_max_deflection, 2},
  {"r_oblique_shock_max_deflection_propagate", (DL_FUNC)&r_oblique_shock_max_deflection_propagate, 3},
  {"r_oblique_shock_max_deflection_f32", (DL_FUNC)&r_oblique_shock_max_deflection_f32, 2},
  {"r_oblique_shock_max_deflection_f32_propagate", (DL_FUNC)&r_oblique_shock_max_deflection_f32_propagate, 3},
  {"r_oblique_shock_max_deflection_wave_angle", (DL_FUNC)&r_oblique_shock_max_deflection_wave_angle, 2},
  {"r_oblique_shock_max_deflection_wave_angle_propagate", (DL_FUNC)&r_oblique_shock_max_deflection_wave_angle_propagate, 3},
  {"r_oblique_shock_max_deflection_wave_angle_f32", (DL_FUNC)&r_oblique_shock_max_deflection_wave_angle_f32, 2},
  {"r_oblique_shock_max_deflection_wave_angle_f32_propagate", (DL_FUNC)&r_oblique_shock_max_deflection_wave_angle_f32_propagate, 3},
  {"r_oblique_shock_sonic_wave_angle", (DL_FUNC)&r_oblique_shock_sonic_wave_angle, 2},
  {"r_oblique_shock_sonic_wave_angle_propagate", (DL_FUNC)&r_oblique_shock_sonic_wave_angle_propagate, 3},
  {"r_oblique_shock_sonic_wave_angle_f32", (DL_FUNC)&r_oblique_shock_sonic_wave_angle_f32, 2},
  {"r_oblique_shock_sonic_wave_angle_f32_propagate", (DL_FUNC)&r_oblique_shock_sonic_wave_angle_f32_propagate, 3},
  {"r_oblique_shock_sonic_deflection", (DL_FUNC)&r_oblique_shock_sonic_deflection, 2},
  {"r_oblique_shock_sonic_deflection_propagate", (DL_FUNC)&r_oblique_shock_sonic_deflection_propagate, 3},
  {"r_oblique_shock_sonic_deflection_f32", (DL_FUNC)&r_oblique_shock_sonic_deflection_f32, 2},
  {"r_oblique_shock_sonic_deflection_f32_propagate", (DL_FUNC)&r_oblique_shock_sonic_deflection_f32_propagate, 3},
  {"r_prandtl_meyer_angle", (DL_FUNC)&r_prandtl_meyer_angle, 2},
  {"r_prandtl_meyer_angle_propagate", (DL_FUNC)&r_prandtl_meyer_angle_propagate, 3},
  {"r_prandtl_meyer_angle_f32", (DL_FUNC)&r_prandtl_meyer_angle_f32, 2},
  {"r_prandtl_meyer_angle_f32_propagate", (DL_FUNC)&r_prandtl_meyer_angle_f32_propagate, 3},
  {"r_prandtl_meyer_max_angle", (DL_FUNC)&r_prandtl_meyer_max_angle, 1},
  {"r_prandtl_meyer_max_angle_propagate", (DL_FUNC)&r_prandtl_meyer_max_angle_propagate, 3},
  {"r_prandtl_meyer_max_angle_f32", (DL_FUNC)&r_prandtl_meyer_max_angle_f32, 1},
  {"r_prandtl_meyer_max_angle_f32_propagate", (DL_FUNC)&r_prandtl_meyer_max_angle_f32_propagate, 3},
  {"r_prandtl_meyer_mach", (DL_FUNC)&r_prandtl_meyer_mach, 2},
  {"r_prandtl_meyer_mach_propagate", (DL_FUNC)&r_prandtl_meyer_mach_propagate, 3},
  {"r_prandtl_meyer_mach_f32", (DL_FUNC)&r_prandtl_meyer_mach_f32, 2},
  {"r_prandtl_meyer_mach_f32_propagate", (DL_FUNC)&r_prandtl_meyer_mach_f32_propagate, 3},
  {"r_expansion_fan_mach", (DL_FUNC)&r_expansion_fan_mach, 3},
  {"r_expansion_fan_mach_propagate", (DL_FUNC)&r_expansion_fan_mach_propagate, 3},
  {"r_expansion_fan_mach_f32", (DL_FUNC)&r_expansion_fan_mach_f32, 3},
  {"r_expansion_fan_mach_f32_propagate", (DL_FUNC)&r_expansion_fan_mach_f32_propagate, 3},
  {"r_mach_angle", (DL_FUNC)&r_mach_angle, 1},
  {"r_mach_angle_propagate", (DL_FUNC)&r_mach_angle_propagate, 3},
  {"r_mach_angle_f32", (DL_FUNC)&r_mach_angle_f32, 1},
  {"r_mach_angle_f32_propagate", (DL_FUNC)&r_mach_angle_f32_propagate, 3},
  {"r_fanno_temperature_ratio", (DL_FUNC)&r_fanno_temperature_ratio, 2},
  {"r_fanno_temperature_ratio_propagate", (DL_FUNC)&r_fanno_temperature_ratio_propagate, 3},
  {"r_fanno_temperature_ratio_f32", (DL_FUNC)&r_fanno_temperature_ratio_f32, 2},
  {"r_fanno_temperature_ratio_f32_propagate", (DL_FUNC)&r_fanno_temperature_ratio_f32_propagate, 3},
  {"r_fanno_pressure_ratio", (DL_FUNC)&r_fanno_pressure_ratio, 2},
  {"r_fanno_pressure_ratio_propagate", (DL_FUNC)&r_fanno_pressure_ratio_propagate, 3},
  {"r_fanno_pressure_ratio_f32", (DL_FUNC)&r_fanno_pressure_ratio_f32, 2},
  {"r_fanno_pressure_ratio_f32_propagate", (DL_FUNC)&r_fanno_pressure_ratio_f32_propagate, 3},
  {"r_fanno_density_ratio", (DL_FUNC)&r_fanno_density_ratio, 2},
  {"r_fanno_density_ratio_propagate", (DL_FUNC)&r_fanno_density_ratio_propagate, 3},
  {"r_fanno_density_ratio_f32", (DL_FUNC)&r_fanno_density_ratio_f32, 2},
  {"r_fanno_density_ratio_f32_propagate", (DL_FUNC)&r_fanno_density_ratio_f32_propagate, 3},
  {"r_fanno_velocity_ratio", (DL_FUNC)&r_fanno_velocity_ratio, 2},
  {"r_fanno_velocity_ratio_propagate", (DL_FUNC)&r_fanno_velocity_ratio_propagate, 3},
  {"r_fanno_velocity_ratio_f32", (DL_FUNC)&r_fanno_velocity_ratio_f32, 2},
  {"r_fanno_velocity_ratio_f32_propagate", (DL_FUNC)&r_fanno_velocity_ratio_f32_propagate, 3},
  {"r_fanno_total_pressure_ratio", (DL_FUNC)&r_fanno_total_pressure_ratio, 2},
  {"r_fanno_total_pressure_ratio_propagate", (DL_FUNC)&r_fanno_total_pressure_ratio_propagate, 3},
  {"r_fanno_total_pressure_ratio_f32", (DL_FUNC)&r_fanno_total_pressure_ratio_f32, 2},
  {"r_fanno_total_pressure_ratio_f32_propagate", (DL_FUNC)&r_fanno_total_pressure_ratio_f32_propagate, 3},
  {"r_fanno_friction_parameter", (DL_FUNC)&r_fanno_friction_parameter, 2},
  {"r_fanno_friction_parameter_propagate", (DL_FUNC)&r_fanno_friction_parameter_propagate, 3},
  {"r_fanno_friction_parameter_f32", (DL_FUNC)&r_fanno_friction_parameter_f32, 2},
  {"r_fanno_friction_parameter_f32_propagate", (DL_FUNC)&r_fanno_friction_parameter_f32_propagate, 3},
  {"r_rayleigh_pressure_ratio", (DL_FUNC)&r_rayleigh_pressure_ratio, 2},
  {"r_rayleigh_pressure_ratio_propagate", (DL_FUNC)&r_rayleigh_pressure_ratio_propagate, 3},
  {"r_rayleigh_pressure_ratio_f32", (DL_FUNC)&r_rayleigh_pressure_ratio_f32, 2},
  {"r_rayleigh_pressure_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_pressure_ratio_f32_propagate, 3},
  {"r_rayleigh_temperature_ratio", (DL_FUNC)&r_rayleigh_temperature_ratio, 2},
  {"r_rayleigh_temperature_ratio_propagate", (DL_FUNC)&r_rayleigh_temperature_ratio_propagate, 3},
  {"r_rayleigh_temperature_ratio_f32", (DL_FUNC)&r_rayleigh_temperature_ratio_f32, 2},
  {"r_rayleigh_temperature_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_temperature_ratio_f32_propagate, 3},
  {"r_rayleigh_density_ratio", (DL_FUNC)&r_rayleigh_density_ratio, 2},
  {"r_rayleigh_density_ratio_propagate", (DL_FUNC)&r_rayleigh_density_ratio_propagate, 3},
  {"r_rayleigh_density_ratio_f32", (DL_FUNC)&r_rayleigh_density_ratio_f32, 2},
  {"r_rayleigh_density_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_density_ratio_f32_propagate, 3},
  {"r_rayleigh_velocity_ratio", (DL_FUNC)&r_rayleigh_velocity_ratio, 2},
  {"r_rayleigh_velocity_ratio_propagate", (DL_FUNC)&r_rayleigh_velocity_ratio_propagate, 3},
  {"r_rayleigh_velocity_ratio_f32", (DL_FUNC)&r_rayleigh_velocity_ratio_f32, 2},
  {"r_rayleigh_velocity_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_velocity_ratio_f32_propagate, 3},
  {"r_rayleigh_total_temperature_ratio", (DL_FUNC)&r_rayleigh_total_temperature_ratio, 2},
  {"r_rayleigh_total_temperature_ratio_propagate", (DL_FUNC)&r_rayleigh_total_temperature_ratio_propagate, 3},
  {"r_rayleigh_total_temperature_ratio_f32", (DL_FUNC)&r_rayleigh_total_temperature_ratio_f32, 2},
  {"r_rayleigh_total_temperature_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_total_temperature_ratio_f32_propagate, 3},
  {"r_rayleigh_total_pressure_ratio", (DL_FUNC)&r_rayleigh_total_pressure_ratio, 2},
  {"r_rayleigh_total_pressure_ratio_propagate", (DL_FUNC)&r_rayleigh_total_pressure_ratio_propagate, 3},
  {"r_rayleigh_total_pressure_ratio_f32", (DL_FUNC)&r_rayleigh_total_pressure_ratio_f32, 2},
  {"r_rayleigh_total_pressure_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_total_pressure_ratio_f32_propagate, 3},
  {"r_normal_shock_mach_from_pressure_ratio", (DL_FUNC)&r_normal_shock_mach_from_pressure_ratio, 2},
  {"r_normal_shock_mach_from_pressure_ratio_propagate", (DL_FUNC)&r_normal_shock_mach_from_pressure_ratio_propagate, 3},
  {"r_normal_shock_mach_from_pressure_ratio_f32", (DL_FUNC)&r_normal_shock_mach_from_pressure_ratio_f32, 2},
  {"r_normal_shock_mach_from_pressure_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_mach_from_pressure_ratio_f32_propagate, 3},
  {"r_normal_shock_mach_from_density_ratio", (DL_FUNC)&r_normal_shock_mach_from_density_ratio, 2},
  {"r_normal_shock_mach_from_density_ratio_propagate", (DL_FUNC)&r_normal_shock_mach_from_density_ratio_propagate, 3},
  {"r_normal_shock_mach_from_density_ratio_f32", (DL_FUNC)&r_normal_shock_mach_from_density_ratio_f32, 2},
  {"r_normal_shock_mach_from_density_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_mach_from_density_ratio_f32_propagate, 3},
  {"r_normal_shock_mach_from_temperature_ratio", (DL_FUNC)&r_normal_shock_mach_from_temperature_ratio, 2},
  {"r_normal_shock_mach_from_temperature_ratio_propagate", (DL_FUNC)&r_normal_shock_mach_from_temperature_ratio_propagate, 3},
  {"r_normal_shock_mach_from_temperature_ratio_f32", (DL_FUNC)&r_normal_shock_mach_from_temperature_ratio_f32, 2},
  {"r_normal_shock_mach_from_temperature_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_mach_from_temperature_ratio_f32_propagate, 3},
  {"r_normal_shock_mach_from_total_pressure_ratio", (DL_FUNC)&r_normal_shock_mach_from_total_pressure_ratio, 2},
  {"r_normal_shock_mach_from_total_pressure_ratio_propagate", (DL_FUNC)&r_normal_shock_mach_from_total_pressure_ratio_propagate, 3},
  {"r_normal_shock_mach_from_total_pressure_ratio_f32", (DL_FUNC)&r_normal_shock_mach_from_total_pressure_ratio_f32, 2},
  {"r_normal_shock_mach_from_total_pressure_ratio_f32_propagate", (DL_FUNC)&r_normal_shock_mach_from_total_pressure_ratio_f32_propagate, 3},
  {"r_normal_shock_mach_from_downstream_mach", (DL_FUNC)&r_normal_shock_mach_from_downstream_mach, 2},
  {"r_normal_shock_mach_from_downstream_mach_propagate", (DL_FUNC)&r_normal_shock_mach_from_downstream_mach_propagate, 3},
  {"r_normal_shock_mach_from_downstream_mach_f32", (DL_FUNC)&r_normal_shock_mach_from_downstream_mach_f32, 2},
  {"r_normal_shock_mach_from_downstream_mach_f32_propagate", (DL_FUNC)&r_normal_shock_mach_from_downstream_mach_f32_propagate, 3},
  {"r_fanno_mach_from_temperature_ratio", (DL_FUNC)&r_fanno_mach_from_temperature_ratio, 2},
  {"r_fanno_mach_from_temperature_ratio_propagate", (DL_FUNC)&r_fanno_mach_from_temperature_ratio_propagate, 3},
  {"r_fanno_mach_from_temperature_ratio_f32", (DL_FUNC)&r_fanno_mach_from_temperature_ratio_f32, 2},
  {"r_fanno_mach_from_temperature_ratio_f32_propagate", (DL_FUNC)&r_fanno_mach_from_temperature_ratio_f32_propagate, 3},
  {"r_fanno_mach_from_pressure_ratio", (DL_FUNC)&r_fanno_mach_from_pressure_ratio, 2},
  {"r_fanno_mach_from_pressure_ratio_propagate", (DL_FUNC)&r_fanno_mach_from_pressure_ratio_propagate, 3},
  {"r_fanno_mach_from_pressure_ratio_f32", (DL_FUNC)&r_fanno_mach_from_pressure_ratio_f32, 2},
  {"r_fanno_mach_from_pressure_ratio_f32_propagate", (DL_FUNC)&r_fanno_mach_from_pressure_ratio_f32_propagate, 3},
  {"r_rayleigh_mach_from_pressure_ratio", (DL_FUNC)&r_rayleigh_mach_from_pressure_ratio, 2},
  {"r_rayleigh_mach_from_pressure_ratio_propagate", (DL_FUNC)&r_rayleigh_mach_from_pressure_ratio_propagate, 3},
  {"r_rayleigh_mach_from_pressure_ratio_f32", (DL_FUNC)&r_rayleigh_mach_from_pressure_ratio_f32, 2},
  {"r_rayleigh_mach_from_pressure_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_mach_from_pressure_ratio_f32_propagate, 3},
  {"r_fanno_mach_from_friction_parameter", (DL_FUNC)&r_fanno_mach_from_friction_parameter, 3},
  {"r_fanno_mach_from_friction_parameter_propagate", (DL_FUNC)&r_fanno_mach_from_friction_parameter_propagate, 4},
  {"r_fanno_mach_from_friction_parameter_f32", (DL_FUNC)&r_fanno_mach_from_friction_parameter_f32, 3},
  {"r_fanno_mach_from_friction_parameter_f32_propagate", (DL_FUNC)&r_fanno_mach_from_friction_parameter_f32_propagate, 4},
  {"r_fanno_mach_from_total_pressure_ratio", (DL_FUNC)&r_fanno_mach_from_total_pressure_ratio, 3},
  {"r_fanno_mach_from_total_pressure_ratio_propagate", (DL_FUNC)&r_fanno_mach_from_total_pressure_ratio_propagate, 4},
  {"r_fanno_mach_from_total_pressure_ratio_f32", (DL_FUNC)&r_fanno_mach_from_total_pressure_ratio_f32, 3},
  {"r_fanno_mach_from_total_pressure_ratio_f32_propagate", (DL_FUNC)&r_fanno_mach_from_total_pressure_ratio_f32_propagate, 4},
  {"r_rayleigh_mach_from_total_temperature_ratio", (DL_FUNC)&r_rayleigh_mach_from_total_temperature_ratio, 3},
  {"r_rayleigh_mach_from_total_temperature_ratio_propagate", (DL_FUNC)&r_rayleigh_mach_from_total_temperature_ratio_propagate, 4},
  {"r_rayleigh_mach_from_total_temperature_ratio_f32", (DL_FUNC)&r_rayleigh_mach_from_total_temperature_ratio_f32, 3},
  {"r_rayleigh_mach_from_total_temperature_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_mach_from_total_temperature_ratio_f32_propagate, 4},
  {"r_rayleigh_mach_from_total_pressure_ratio", (DL_FUNC)&r_rayleigh_mach_from_total_pressure_ratio, 3},
  {"r_rayleigh_mach_from_total_pressure_ratio_propagate", (DL_FUNC)&r_rayleigh_mach_from_total_pressure_ratio_propagate, 4},
  {"r_rayleigh_mach_from_total_pressure_ratio_f32", (DL_FUNC)&r_rayleigh_mach_from_total_pressure_ratio_f32, 3},
  {"r_rayleigh_mach_from_total_pressure_ratio_f32_propagate", (DL_FUNC)&r_rayleigh_mach_from_total_pressure_ratio_f32_propagate, 4},
  {"r_oblique_shock_wave_angle", (DL_FUNC)&r_oblique_shock_wave_angle, 4},
  {"r_oblique_shock_wave_angle_propagate", (DL_FUNC)&r_oblique_shock_wave_angle_propagate, 4},
  {"r_oblique_shock_wave_angle_f32", (DL_FUNC)&r_oblique_shock_wave_angle_f32, 4},
  {"r_oblique_shock_wave_angle_f32_propagate", (DL_FUNC)&r_oblique_shock_wave_angle_f32_propagate, 4},
  {"r_conical_shock_flow_taylor_maccoll", (DL_FUNC)&r_conical_shock_flow_taylor_maccoll, 3},
  {"r_conical_shock_flow_taylor_maccoll_f32", (DL_FUNC)&r_conical_shock_flow_taylor_maccoll_f32, 3},
  {"r_conical_shock_max_cone_angle_taylor_maccoll", (DL_FUNC)&r_conical_shock_max_cone_angle_taylor_maccoll, 2},
  {"r_conical_shock_max_cone_angle_taylor_maccoll_f32", (DL_FUNC)&r_conical_shock_max_cone_angle_taylor_maccoll_f32, 2},
  {"r_conical_shock_wave_angle_taylor_maccoll", (DL_FUNC)&r_conical_shock_wave_angle_taylor_maccoll, 4},
  {"r_conical_shock_wave_angle_taylor_maccoll_f32", (DL_FUNC)&r_conical_shock_wave_angle_taylor_maccoll_f32, 4},
  {"r_shock_polar_velocity", (DL_FUNC)&r_shock_polar_velocity, 3},
  {"r_shock_polar_velocity_f32", (DL_FUNC)&r_shock_polar_velocity_f32, 3},
  {"r_shock_polar_pressure", (DL_FUNC)&r_shock_polar_pressure, 3},
  {"r_shock_polar_pressure_f32", (DL_FUNC)&r_shock_polar_pressure_f32, 3},
  {"r_oblique_shock_regular_reflection", (DL_FUNC)&r_oblique_shock_regular_reflection, 4},
  {"r_oblique_shock_regular_reflection_f32", (DL_FUNC)&r_oblique_shock_regular_reflection_f32, 4},
  {"r_end_wall_reflected_shock_pressure_ratio", (DL_FUNC)&r_end_wall_reflected_shock_pressure_ratio, 2},
  {"r_end_wall_reflected_shock_pressure_ratio_f32", (DL_FUNC)&r_end_wall_reflected_shock_pressure_ratio_f32, 2},
  {"r_vibrational_gamma", (DL_FUNC)&r_vibrational_gamma, 3},
  {"r_vibrational_gamma_f32", (DL_FUNC)&r_vibrational_gamma_f32, 3},
  {"r_vibrational_isentropic_mach", (DL_FUNC)&r_vibrational_isentropic_mach, 4},
  {"r_vibrational_isentropic_mach_f32", (DL_FUNC)&r_vibrational_isentropic_mach_f32, 4},
  {"r_vibrational_isentropic_pressure_ratio", (DL_FUNC)&r_vibrational_isentropic_pressure_ratio, 4},
  {"r_vibrational_isentropic_pressure_ratio_f32", (DL_FUNC)&r_vibrational_isentropic_pressure_ratio_f32, 4},
  {"r_vibrational_normal_shock", (DL_FUNC)&r_vibrational_normal_shock, 4},
  {"r_vibrational_normal_shock_f32", (DL_FUNC)&r_vibrational_normal_shock_f32, 4},
  {"r_isothermal_choke_pressure_ratio", (DL_FUNC)&r_isothermal_choke_pressure_ratio, 1},
  {"r_isothermal_mass_flux", (DL_FUNC)&r_isothermal_mass_flux, 7},
  {"r_isothermal_outlet_pressure", (DL_FUNC)&r_isothermal_outlet_pressure, 7},
  {"r_isothermal_inlet_pressure", (DL_FUNC)&r_isothermal_inlet_pressure, 7},
  {"r_adiabatic_mass_flux", (DL_FUNC)&r_adiabatic_mass_flux, 6},
  {"r_volumetric_flow_at_reference", (DL_FUNC)&r_volumetric_flow_at_reference, 4},
  {"r_isothermal_choke_pressure_ratio_f32", (DL_FUNC)&r_isothermal_choke_pressure_ratio_f32, 1},
  {"r_isothermal_mass_flux_f32", (DL_FUNC)&r_isothermal_mass_flux_f32, 7},
  {"r_isothermal_outlet_pressure_f32", (DL_FUNC)&r_isothermal_outlet_pressure_f32, 7},
  {"r_isothermal_inlet_pressure_f32", (DL_FUNC)&r_isothermal_inlet_pressure_f32, 7},
  {"r_adiabatic_mass_flux_f32", (DL_FUNC)&r_adiabatic_mass_flux_f32, 6},
  {"r_volumetric_flow_at_reference_f32", (DL_FUNC)&r_volumetric_flow_at_reference_f32, 4},
  {"r_version", (DL_FUNC)&r_version, 0},
  {"r_error_kind", (DL_FUNC)&r_error_kind, 1},
  {"r_error_kind_name", (DL_FUNC)&r_error_kind_name, 1},
  {"r_status_name", (DL_FUNC)&r_status_name, 1},
  {NULL, NULL, 0}};

void R_init_ricemathfluidcompressible(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}

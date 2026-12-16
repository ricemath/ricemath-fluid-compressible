/* C smoke test: the header and the Rust library must agree. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_fluid_compressible.h"
#include "ricemath_fluid_compressible_x28.h"

static int checks;
static int failures;

static void check(int passed, const char *name)
{
    checks += 1;
    if (!passed) {
        failures += 1;
        printf("FAILED: %s\n", name);
    }
}

static void check_value(int32_t status, double value, const char *name)
{
    check(status == RM_COMP_OK && isfinite(value) != 0, name);
}

/* Calls name##S once; the output goes to v. */
#define CALL(S, name, ...) \
    do { \
        const int32_t status = name##S(__VA_ARGS__, &v, NULL); \
        check_value(status, (double)v, #name #S); \
    } while (0)

#define LOCALS(T) \
    const T g = (T)1.4; \
    const T m = (T)2.0; \
    T v = (T)0

/* All 100 core functions for one type T and name ending S. */
#define CALLS(T, S) \
    static void isentropic_calls##S(void) \
    { \
        LOCALS(T); \
        CALL(S, rm_comp_isentropic_temperature_ratio, g, m); \
        CALL(S, rm_comp_isentropic_pressure_ratio, g, m); \
        CALL(S, rm_comp_isentropic_density_ratio, g, m); \
        CALL(S, rm_comp_isentropic_area_ratio, g, m); \
        CALL(S, rm_comp_isentropic_mach_from_temperature_ratio, g, (T)1.8); \
        CALL(S, rm_comp_isentropic_mach_from_pressure_ratio, g, (T)7.824449); \
        CALL(S, rm_comp_isentropic_mach_from_density_ratio, g, (T)4.0); \
        CALL(S, rm_comp_isentropic_mach_from_area_ratio, g, (T)1.6875, RM_COMP_SUBSONIC); \
    } \
    static void shock_calls##S(void) \
    { \
        LOCALS(T); \
        CALL(S, rm_comp_normal_shock_mach, g, m); \
        CALL(S, rm_comp_normal_shock_mach_from_downstream_mach, g, v); \
        CALL(S, rm_comp_normal_shock_pressure_ratio, g, m); \
        CALL(S, rm_comp_normal_shock_mach_from_pressure_ratio, g, v); \
        CALL(S, rm_comp_normal_shock_density_ratio, g, m); \
        CALL(S, rm_comp_normal_shock_mach_from_density_ratio, g, v); \
        CALL(S, rm_comp_normal_shock_temperature_ratio, g, m); \
        CALL(S, rm_comp_normal_shock_mach_from_temperature_ratio, g, v); \
        CALL(S, rm_comp_normal_shock_total_pressure_ratio, g, m); \
        CALL(S, rm_comp_normal_shock_mach_from_total_pressure_ratio, g, v); \
        CALL(S, rm_comp_normal_shock_pitot_ratio, g, m); \
    } \
    static void angle_calls##S(void) \
    { \
        LOCALS(T); \
        CALL(S, rm_comp_oblique_shock_deflection, g, m, (T)0.7); \
        CALL(S, rm_comp_oblique_shock_downstream_mach, g, m, (T)0.7); \
        CALL(S, rm_comp_oblique_shock_max_deflection, g, m); \
        CALL(S, rm_comp_oblique_shock_max_deflection_wave_angle, g, m); \
        CALL(S, rm_comp_oblique_shock_sonic_wave_angle, g, m); \
        CALL(S, rm_comp_oblique_shock_sonic_deflection, g, m); \
        CALL(S, rm_comp_oblique_shock_wave_angle, g, m, (T)0.2, RM_COMP_WEAK); \
        CALL(S, rm_comp_prandtl_meyer_angle, g, m); \
        CALL(S, rm_comp_prandtl_meyer_max_angle, g); \
        CALL(S, rm_comp_prandtl_meyer_mach, g, (T)0.5); \
        CALL(S, rm_comp_expansion_fan_mach, g, m, (T)0.1); \
        CALL(S, rm_comp_mach_angle, m); \
    } \
    static void fanno_calls##S(void) \
    { \
        LOCALS(T); \
        CALL(S, rm_comp_fanno_temperature_ratio, g, m); \
        CALL(S, rm_comp_fanno_mach_from_temperature_ratio, g, v); \
        CALL(S, rm_comp_fanno_pressure_ratio, g, m); \
        CALL(S, rm_comp_fanno_mach_from_pressure_ratio, g, v); \
        CALL(S, rm_comp_fanno_density_ratio, g, m); \
        CALL(S, rm_comp_fanno_velocity_ratio, g, m); \
        CALL(S, rm_comp_fanno_total_pressure_ratio, g, m); \
        CALL(S, rm_comp_fanno_mach_from_total_pressure_ratio, g, v, RM_COMP_SUPERSONIC); \
        CALL(S, rm_comp_fanno_friction_parameter, g, m); \
        CALL(S, rm_comp_fanno_mach_from_friction_parameter, g, v, RM_COMP_SUPERSONIC); \
    } \
    static void rayleigh_calls##S(void) \
    { \
        LOCALS(T); \
        CALL(S, rm_comp_rayleigh_pressure_ratio, g, m); \
        CALL(S, rm_comp_rayleigh_mach_from_pressure_ratio, g, v); \
        CALL(S, rm_comp_rayleigh_temperature_ratio, g, m); \
        CALL(S, rm_comp_rayleigh_density_ratio, g, m); \
        CALL(S, rm_comp_rayleigh_velocity_ratio, g, m); \
        CALL(S, rm_comp_rayleigh_total_temperature_ratio, g, m); \
        CALL(S, rm_comp_rayleigh_mach_from_total_temperature_ratio, g, v, RM_COMP_SUPERSONIC); \
        CALL(S, rm_comp_rayleigh_total_pressure_ratio, g, m); \
        CALL(S, rm_comp_rayleigh_mach_from_total_pressure_ratio, g, v, RM_COMP_SUPERSONIC); \
    } \
    static void all_calls##S(void) \
    { \
        isentropic_calls##S(); \
        shock_calls##S(); \
        angle_calls##S(); \
        fanno_calls##S(); \
        rayleigh_calls##S(); \
    }

/* The f64 names have no ending. */
CALLS(double, )
CALLS(float, _f32)

static void exact_checks(void)
{
    double v = 0.0;
    float w = 0.0F;
    int32_t status;

    status = rm_comp_isentropic_temperature_ratio(1.4, 1.0, &v, NULL);
    check(status == RM_COMP_OK && v == 1.2, "exact isentropic temperature ratio");
    status = rm_comp_isentropic_area_ratio(1.4, 1.0, &v, NULL);
    check(status == RM_COMP_OK && v == 1.0, "exact isentropic area ratio");
    status = rm_comp_rayleigh_pressure_ratio(3.0, 0.0, &v, NULL);
    check(status == RM_COMP_OK && v == 4.0, "exact rayleigh pressure ratio");
    status = rm_comp_rayleigh_density_ratio(3.0, 0.5, &v, NULL);
    check(status == RM_COMP_OK && v == 1.75, "exact rayleigh density ratio");
    status = rm_comp_fanno_friction_parameter(1.4, 1.0, &v, NULL);
    check(status == RM_COMP_OK && v == 0.0, "exact fanno friction parameter");
    status = rm_comp_prandtl_meyer_angle(1.4, 1.0, &v, NULL);
    check(status == RM_COMP_OK && v == 0.0, "exact prandtl-meyer angle");
    status = rm_comp_expansion_fan_mach(1.4, 1.0, 0.0, &v, NULL);
    check(status == RM_COMP_OK && v == 1.0, "exact expansion fan mach");
    status = rm_comp_rayleigh_pressure_ratio_f32(3.0F, 0.0F, &w, NULL);
    check(status == RM_COMP_OK && w == 4.0F, "exact rayleigh pressure ratio f32");
    status = rm_comp_isentropic_pressure_ratio(1.4, 2.0, &v, NULL);
    check(status == RM_COMP_OK && fabs(v - 7.824449066867263) <= 1e-13, "example pressure ratio");
    status = rm_comp_isentropic_area_ratio(1.4, 2.0, &v, NULL);
    check(status == RM_COMP_OK && fabs(v - 1.6875) <= 1e-14, "example area ratio");
}

#define ERROR_CHECKS(T, S) \
    static void error_checks##S(void) \
    { \
        T v = (T)-123; \
        check(rm_comp_isentropic_pressure_ratio##S((T)1, (T)2, &v, NULL) == 257 && v == (T)-123, "bad gamma" #S); \
        check(rm_comp_isentropic_pressure_ratio##S((T)1.4, (T)-1, &v, NULL) == 513 && v == (T)-123, "bad mach" #S); \
        check(rm_comp_isentropic_pressure_ratio##S((T)1.4, (T)2, NULL, NULL) == 772, "null out" #S); \
        check(rm_comp_isentropic_mach_from_area_ratio##S((T)1.4, (T)2, 9, &v, NULL) == 769 && v == (T)-123, "bad regime" #S); \
        check(rm_comp_oblique_shock_wave_angle##S((T)1.4, (T)2, (T)0.1, 9, &v, NULL) == 1025 && v == (T)-123, "bad branch" #S); \
        check(rm_comp_mach_angle##S((T)2, NULL, NULL) == 516, "null mach angle" #S); \
        check(rm_comp_oblique_shock_wave_angle##S((T)1.4, (T)2, (T)1, RM_COMP_WEAK, &v, NULL) == RM_COMP_NO_VALUE && v == (T)-123, "detached shock" #S); \
        check(rm_comp_isentropic_pressure_ratio##S((T)1.4, (T)2, &v, NULL) == RM_COMP_OK, "valid after errors" #S); \
    }
ERROR_CHECKS(double, )
ERROR_CHECKS(float, _f32)

static void string_checks(void)
{
    static const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence",
                                        "null_pointer", "panic", "unknown_error"};
    int32_t code;
    for (code = 0; code <= RM_COMP_UNKNOWN_ERROR; code += 1) {
        check(strcmp(rm_comp_status_name(code), names[code]) == 0, names[code]);
        check(strcmp(rm_comp_error_kind_name(code), names[code]) == 0, names[code]);
        check(strcmp(rm_comp_error_kind_name(code + 256), names[code]) == 0, names[code]);
    }
    check(strcmp(rm_comp_status_name(99), "unknown") == 0, "status name of 99");
    check(rm_comp_error_kind(513) == 1, "decode 513");
    check(strcmp(rm_comp_error_kind_name(99), "unknown") == 0, "unknown kind");
    check(rm_comp_version()[0] != '\0', "version is not empty");
}

static void detail_checks(void)
{
    rm_comp_error_detail d;
    rm_comp_error_detail zero;
    double v = 0.0;
    memset(&zero, 0, sizeof(zero));
    check(sizeof(rm_comp_error_detail) == 208, "detail size");
    check(offsetof(rm_comp_error_detail, code) == 0, "detail code offset");
    check(offsetof(rm_comp_error_detail, set) == 4, "detail set offset");
    check(offsetof(rm_comp_error_detail, expected) == 8, "detail expected offset");
    check(offsetof(rm_comp_error_detail, found) == 16, "detail found offset");
    check(offsetof(rm_comp_error_detail, index) == 24, "detail index offset");
    check(offsetof(rm_comp_error_detail, expected_value) == 32, "detail expected value offset");
    check(offsetof(rm_comp_error_detail, found_value) == 40, "detail found value offset");
    check(offsetof(rm_comp_error_detail, field) == 48, "detail field offset");
    check(offsetof(rm_comp_error_detail, reason) == 80, "detail reason offset");
    memset(&d, 7, sizeof(d));
    check(rm_comp_isentropic_pressure_ratio(1, 2, &v, &d) == 257, "detail error status");
    check(d.code == 257 && strcmp(d.field, "gamma") == 0, "detail field");
    check(strcmp(d.reason, "must be finite and greater than 1") == 0, "detail reason");
    check(rm_comp_isentropic_pressure_ratio(1.4, 2, &v, &d) == 0, "detail success status");
    /* Success guarantees zero bytes, including the floating-point fields. */
    check(memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof(d)) == 0,
          "detail cleared on success");
}

static void x28_checks(void)
{
    double out[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    float single[6] = {0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.0F};
    check(rm_comp_conical_shock_flow_taylor_maccoll(1.4, 3.0, 0.6, out, NULL) == RM_COMP_OK && out[0] > 0.0, "cone flow");
    check(rm_comp_oblique_shock_regular_reflection(1.4, 3.0, 0.5, RM_COMP_WEAK, out, NULL) == RM_COMP_OK && out[5] > 1.0, "reflection");
    check(rm_comp_shock_polar_velocity_f32(1.4F, 2.0F, 0.9F, single, NULL) == RM_COMP_OK && single[0] > 0.0F, "polar f32");
    check(rm_comp_vibrational_normal_shock(1.4, 3056.0, 3.0, 300.0, out, NULL) == RM_COMP_OK && out[0] > 1.0, "vibrational shock");
}

int main(void)
{
    x28_checks();
    all_calls();
    all_calls_f32();
    exact_checks();
    error_checks();
    error_checks_f32();
    string_checks();
    detail_checks();
    printf("checks: %d\n", checks);
    return failures == 0 ? 0 : 1;
}

/* C smoke test: the header and the Rust library must agree. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_fluid_compressible.h"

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
        status = name##S(__VA_ARGS__, &v); \
        check_value(status, (double)v, #name #S); \
    } while (0)

/* All 100 core functions for one type T and name ending S. */
#define CALLS(T, S) \
    static void isentropic_calls##S(void) \
    { \
        const T g = (T)1.4; \
        const T m = (T)2.0; \
        T v = (T)0; \
        int32_t status; \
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
        const T g = (T)1.4; \
        const T m = (T)2.0; \
        T v = (T)0; \
        int32_t status; \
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
        const T g = (T)1.4; \
        const T m = (T)2.0; \
        T v = (T)0; \
        int32_t status; \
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
        const T g = (T)1.4; \
        const T m = (T)2.0; \
        T v = (T)0; \
        int32_t status; \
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
        const T g = (T)1.4; \
        const T m = (T)2.0; \
        T v = (T)0; \
        int32_t status; \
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

static void layout_checks(void)
{
    check(sizeof(rm_comp_error) == 128, "sizeof(rm_comp_error) == 128");
    check(offsetof(rm_comp_error, status) == 0, "offset of status is 0");
    check(offsetof(rm_comp_error, name) == 4, "offset of name is 4");
    check(offsetof(rm_comp_error, reason) == 32, "offset of reason is 32");
}

static void exact_checks(void)
{
    double v = 0.0;
    float w = 0.0F;
    int32_t status;

    status = rm_comp_isentropic_temperature_ratio(1.4, 1.0, &v);
    check(status == RM_COMP_OK && v == 1.2, "exact isentropic temperature ratio");
    status = rm_comp_isentropic_area_ratio(1.4, 1.0, &v);
    check(status == RM_COMP_OK && v == 1.0, "exact isentropic area ratio");
    status = rm_comp_rayleigh_pressure_ratio(3.0, 0.0, &v);
    check(status == RM_COMP_OK && v == 4.0, "exact rayleigh pressure ratio");
    status = rm_comp_rayleigh_density_ratio(3.0, 0.5, &v);
    check(status == RM_COMP_OK && v == 1.75, "exact rayleigh density ratio");
    status = rm_comp_fanno_friction_parameter(1.4, 1.0, &v);
    check(status == RM_COMP_OK && v == 0.0, "exact fanno friction parameter");
    status = rm_comp_prandtl_meyer_angle(1.4, 1.0, &v);
    check(status == RM_COMP_OK && v == 0.0, "exact prandtl-meyer angle");
    status = rm_comp_expansion_fan_mach(1.4, 1.0, 0.0, &v);
    check(status == RM_COMP_OK && v == 1.0, "exact expansion fan mach");
    status = rm_comp_rayleigh_pressure_ratio_f32(3.0F, 0.0F, &w);
    check(status == RM_COMP_OK && w == 4.0F, "exact rayleigh pressure ratio f32");

    status = rm_comp_isentropic_pressure_ratio(1.4, 2.0, &v);
    check(status == RM_COMP_OK && fabs(v - 7.824449066867263) <= 1e-13, "crate example pressure ratio");
    status = rm_comp_isentropic_area_ratio(1.4, 2.0, &v);
    check(status == RM_COMP_OK && fabs(v - 1.6875) <= 1e-14, "crate example area ratio");
}

/* The record of the last call has this status and argument name. */
static void check_record(int32_t status, const char *name, const char *label)
{
    rm_comp_error e;
    const int32_t got = rm_comp_last_error(&e);

    check(got == RM_COMP_OK && e.status == status && strcmp(e.name, name) == 0, label);
}

static void error_checks(void)
{
    const double marker = -123.0;
    double v = marker;
    int32_t status;

    status = rm_comp_isentropic_pressure_ratio(1.0, 2.0, &v);
    check(status == RM_COMP_INVALID_INPUT && v == marker, "bad gamma: status 1, no write");
    check_record(RM_COMP_INVALID_INPUT, "gamma", "bad gamma: record");
    status = rm_comp_oblique_shock_wave_angle(1.4, 2.0, 1.0, RM_COMP_WEAK, &v);
    check(status == RM_COMP_NO_VALUE && v == marker, "detached shock: status 2, no write");
    status = rm_comp_isentropic_pressure_ratio(1.4, 2.0, NULL);
    check(status == RM_COMP_NULL_POINTER, "null out: status 4");
    status = rm_comp_isentropic_mach_from_area_ratio(1.4, 1.6875, 2, &v);
    check(status == RM_COMP_INVALID_INPUT && v == marker, "regime 2: status 1, no write");
    check_record(RM_COMP_INVALID_INPUT, "regime", "regime 2: record");
    status = rm_comp_isentropic_pressure_ratio(1.4, 2.0, &v);
    check(status == RM_COMP_OK, "valid call after errors");
    check_record(RM_COMP_OK, "", "success clears the record");
}

static void string_checks(void)
{
    static const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence",
                                        "null_pointer", "panic", "unknown_error"};
    int32_t code;

    for (code = 0; code <= RM_COMP_UNKNOWN_ERROR; code += 1) {
        check(strcmp(rm_comp_status_name(code), names[code]) == 0, names[code]);
    }
    check(strcmp(rm_comp_status_name(99), "unknown") == 0, "status name of 99");
    check(rm_comp_version()[0] != '\0', "version is not empty");
}

int main(void)
{
    layout_checks();
    all_calls();
    all_calls_f32();
    exact_checks();
    error_checks();
    string_checks();
    printf("checks: %d\n", checks);
    return failures == 0 ? 0 : 1;
}

#include "harness.h"
#include "ricemath_fluid_compressible.h"
#include "ricemath_fluid_compressible_nozzle_pipeline.h"
#include "ricemath_fluid_compressible_pipe_flow.h"
#include "xll_abi.h"
#include <errno.h>
#include <libloaderapi.h>
#include <limits.h>
#include <math.h>
#include <minwindef.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct { const char *name; const char *shape; unsigned valid; } ReplayRow;
#define UDF(name, id, shape, help) {#name, #shape, 0},
static ReplayRow replay_rows[] = {
#include "udf_list.h"
};
#undef UDF
static ReplayRow *find_row(const char *name) {
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) {
        if (strcmp(name, replay_rows[i].name) == 0) { return &replay_rows[i]; }
    }
    return NULL;
}
/* A header line has a plain double call, or an uncertain call with measured inputs, not f32. */
static void check_header(const char *path, const char *marker, const char *suffix) {
    FILE *header = fopen(path, "r");
    harness_check(header != NULL, "C export header for coverage");
    if (header == NULL) { return; }
    char line[1024]; char name[128];
    while (fgets(line, sizeof line, header) != NULL) {
        if (sscanf(line, "int32_t rm_comp_%127[^ (](", name) == 1 &&
            strstr(line, marker) != NULL && strstr(name, "_f32") == NULL) {
            size_t length = strlen(name);
            if (suffix[0] != '\0' && (length < 2 || strcmp(name + length - 2, suffix) != 0)) { continue; }
            if (find_row(name) == NULL) { (void)fprintf(stderr, "Missing UDF: rm_comp_%s\n", name); harness_check(0, name); }
        }
    }
    harness_check(ferror(header) == 0, "read C export header");
    harness_check(fclose(header) == 0, "close C export header");
}
void check_coverage(void) {
    check_header("capi/include/ricemath_fluid_compressible.h", "(double", "");
    check_header("capi/include/ricemath_fluid_compressible_x28.h", "(double", "");
    check_header("capi/include/ricemath_fluid_compressible_nozzle_pipeline.h", "int32_t rm_comp_", "");
    check_header("capi/include/ricemath_fluid_compressible_pipe_flow.h", "int32_t rm_comp_", "");
    check_header("capi/include/ricemath_fluid_compressible_uncertain_calls.h", "(rm_measured ", "_u");
    check_header("capi/include/ricemath_fluid_compressible_uncertain_x28.h", "(rm_measured ", "_u");
}
static int parse_bits(const char *field, double *value) {
    if (strlen(field) != 16) { return 0; }
    char *end = NULL; errno = 0;
    uint64_t raw = strtoull(field, &end, 16);
    if (errno != 0 || end == field || *end != '\0') { return 0; }
    memcpy(value, &raw, sizeof raw); return 1;
}
static XLOPER12 *replay_call(HMODULE module, const ReplayRow *row, const double *args, double branch) {
    char symbol[160]; (void)snprintf(symbol, sizeof symbol, "xll_%s", row->name);
    FARPROC address = GetProcAddress(module, symbol);
    harness_check(address != NULL, symbol);
    if (address == NULL) { return NULL; }
#define CALL(shape_name, signature, ...) \
    if (strcmp(row->shape, #shape_name) == 0) { \
        typedef XLOPER12 *(WINAPI *Call) signature; Call call; \
        _Static_assert(sizeof call == sizeof address, "UDF pointer size"); \
        memcpy((void *)&call, (const void *)&address, sizeof call); return call(__VA_ARGS__); }
    CALL(B, (double), args[0])
    CALL(BB, (double, double), args[0], args[1])
    CALL(BBB, (double, double, double), args[0], args[1], args[2])
    CALL(BBI, (double, double, double), args[0], args[1], branch)
    CALL(BBBI, (double, double, double, double), args[0], args[1], args[2], branch)
#undef CALL
    harness_check(0, "unknown UDF shape"); return NULL;
}
static int decimal(const char *text, int *value) {
    char *end = NULL; errno = 0; long long parsed = strtoll(text, &end, 10);
    if (errno != 0 || end == text || (*end != '\0' && *end != '\n') || parsed < INT_MIN || parsed > INT_MAX) { return 0; }
    *value = (int)parsed; return 1;
}
static int arguments(char *encoded, const ReplayRow *row, double *args) {
    size_t count = 0; const char *part = strtok(encoded, ",");
    while (part != NULL && count < 3) {
        if (!parse_bits(part, &args[count])) { return 0; }
        ++count; part = strtok(NULL, ",");
    }
    size_t wanted = strlen(row->shape);
    if (row->shape[wanted - 1] == 'I') { --wanted; }
    return part == NULL && count == wanted;
}
static int same_result(const XLOPER12 *actual, int status, const char *expected) {
    if (actual == NULL) { return 0; }
    if (status == RM_COMP_OK) {
        double value = 0;
        if (!parse_bits(expected, &value)) { return 0; }
        return actual->xltype == xltypeNum && harness_bits(actual->val.num) == harness_bits(value);
    }
    if (strcmp(expected, "-") != 0) { return 0; }
    int32_t kind = rm_comp_error_kind(status);
    int32_t error = kind == RM_COMP_INVALID_INPUT || kind == RM_COMP_NO_VALUE ? xlerrNum : xlerrValue;
    return actual->xltype == xltypeErr && actual->val.err == error;
}
static void test_branch_inputs(HMODULE module, const ReplayRow *row, const double *args) {
    if (strchr(row->shape, 'I') == NULL) { return; }
    const double invalid[] = {-1, 2, 0.5, NAN, INFINITY, 1e300};
    for (size_t i = 0; i < sizeof invalid / sizeof invalid[0]; ++i) {
        const XLOPER12 *actual = replay_call(module, row, args, invalid[i]);
        harness_check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum, "checked Excel branch input");
    }
}
static int replay_line(HMODULE module, const char *line, unsigned *skipped) {
    char type[8]; char name[128]; char encoded[128]; char expected[32]; char field[64];
    char branch_text[16]; char status_text[16]; int branch = -1; int status = -1;
    if (sscanf(line, "R\t%7s\t%127s\t%15s\t%127s\t%15s\t%31s\t%63s", type, name, branch_text, encoded, status_text, expected, field) != 7) { return 0; }
    if (strcmp(type, "f32") == 0) { return 1; }
    if (strcmp(type, "f64") != 0) { return 0; }
    ReplayRow *row = find_row(name);
    if (row == NULL) { ++*skipped; return 1; }
    if (!decimal(branch_text, &branch) || !decimal(status_text, &status)) { return 0; }
    double args[3] = {0};
    if (!arguments(encoded, row, args)) { return 0; }
    const XLOPER12 *actual = replay_call(module, row, args, (double)branch);
    int same = same_result(actual, status, expected);
    if (same && status == RM_COMP_OK) {
        if (row->valid == 0) { test_branch_inputs(module, row, args); }
        ++row->valid;
    }
    return same;
}
/* Reference rows: tests/data/uncertain_reference.tsv. Rows with standard deviations of the inputs have
 * function, label, inputs, deviations, value, gradient, std_dev. Rows of the X28 functions have
 * function, label, inputs, value, gradient: the test sets each deviation to 1e-3 of the input. */
#define REF_FIELDS 24
typedef struct { const char *function; const char *output; unsigned index; } OutputName;
static const OutputName output_names[] = {
    {"conical_shock_flow_taylor_maccoll", "cone_angle", 0}, {"conical_shock_flow_taylor_maccoll", "surface_mach", 1},
    {"conical_shock_flow_taylor_maccoll", "surface_pressure_ratio", 2}, {"shock_polar_velocity", "u", 0},
    {"shock_polar_velocity", "v", 1}, {"shock_polar_pressure", "deflection", 0}, {"shock_polar_pressure", "pressure_ratio", 1},
    {"oblique_shock_regular_reflection", "deflection", 0}, {"oblique_shock_regular_reflection", "intermediate_mach", 1},
    {"oblique_shock_regular_reflection", "reflected_wave_angle", 2}, {"oblique_shock_regular_reflection", "wall_angle", 3},
    {"oblique_shock_regular_reflection", "downstream_mach", 4}, {"oblique_shock_regular_reflection", "pressure_ratio", 5},
    {"vibrational_normal_shock", "pressure_ratio", 0}, {"vibrational_normal_shock", "density_ratio", 1},
    {"vibrational_normal_shock", "temperature_ratio", 2},
};
/* The largest cone angle is a numerical peak: the Rust test compares its gradient at 1e-4. */
static double tolerance = 1e-7;
static int near_value(double actual, double expected) {
    return fabs(actual - expected) <= tolerance * fabs(expected) + 1e-12;
}
static size_t split_tabs(char *line, char **fields, size_t capacity) {
    size_t count = 0; char *cursor = line;
    while (count < capacity) {
        fields[count++] = cursor;
        char *tab = strchr(cursor, '\t');
        if (tab == NULL) { break; }
        *tab = '\0'; cursor = tab + 1;
    }
    return count;
}
static unsigned real_count(const char *shape) {
    unsigned numbers = 0;
    for (const char *p = shape; *p != '\0'; ++p) { numbers += *p == 'B' ? 1U : 0U; }
    return numbers;
}
static XLOPER12 *call_numbers(HMODULE module, const char *name, const double *a, int count) {
    char symbol[160]; (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
    FARPROC address = GetProcAddress(module, symbol);
    harness_check(address != NULL, symbol);
    if (address == NULL) { return NULL; }
#define CASE(n, signature, ...) \
    if (count == (n)) { typedef XLOPER12 *(WINAPI *Call) signature; Call call; \
        _Static_assert(sizeof call == sizeof address, "UDF pointer size"); \
        memcpy((void *)&call, (const void *)&address, sizeof call); return call(__VA_ARGS__); }
    CASE(1, (double), a[0])
    CASE(2, (double, double), a[0], a[1])
    CASE(3, (double, double, double), a[0], a[1], a[2])
    CASE(4, (double, double, double, double), a[0], a[1], a[2], a[3])
    CASE(5, (double, double, double, double, double), a[0], a[1], a[2], a[3], a[4])
    CASE(6, (double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5])
    CASE(7, (double, double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    CASE(8, (double, double, double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
    CASE(9, (double, double, double, double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8])
    CASE(10, (double, double, double, double, double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9])
    CASE(11, (double, double, double, double, double, double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10])
    CASE(12, (double, double, double, double, double, double, double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11])
    CASE(13, (double, double, double, double, double, double, double, double, double, double, double, double, double), a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12])
#undef CASE
    harness_check(0, "UDF argument count"); return NULL;
}
static int is_error(const XLOPER12 *value) { return value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum; }
static int cell_is(const XLOPER12 *value, size_t index, double expected) {
    if (value == NULL || value->xltype != xltypeMulti || index >= (size_t)value->val.array.columns) { return 0; }
    const XLOPER12 *cell = &value->val.array.lparray[index];
    return cell->xltype == xltypeNum && near_value(cell->val.num, expected);
}
typedef struct {
    unsigned n; int branched; double x[4]; double u[4]; double branch; double expected; double deviation; size_t index;
} RefRow;
static int invalid_call(HMODULE module, const char *name, const double *a, int count) {
    return is_error(call_numbers(module, name, a, count));
}
/* One invalid input of each kind for a function: a NaN number, a bad branch code, a bad deviation. */
static void invalid_plain(HMODULE module, const ReplayRow *row, const RefRow *ref) {
    double a[9] = {0}; int count = (int)ref->n + (ref->branched ? 1 : 0);
    for (unsigned i = 0; i < ref->n; ++i) { a[i] = ref->x[i]; }
    if (ref->branched) { a[ref->n] = ref->branch; }
    a[0] = NAN; harness_check(invalid_call(module, row->name, a, count), "plain NaN input is #NUM!");
    if (ref->branched) {
        a[0] = ref->x[0]; a[ref->n] = 2;
        harness_check(invalid_call(module, row->name, a, count), "plain branch 2 is #NUM!");
    }
}
static void invalid_uncertain(HMODULE module, const ReplayRow *row, const RefRow *ref) {
    double a[9] = {0}; size_t numbers = ref->n; int count = (int)(2 * numbers) + (ref->branched ? 1 : 0);
    for (unsigned i = 0; i < ref->n; ++i) { a[2 * (size_t)i] = ref->x[i]; a[2 * (size_t)i + 1] = ref->u[i]; }
    if (ref->branched) { a[2 * numbers] = ref->branch; }
    a[1] = -1; harness_check(invalid_call(module, row->name, a, count), "negative deviation is #NUM!");
    a[1] = ref->u[0]; a[0] = NAN; harness_check(invalid_call(module, row->name, a, count), "uncertain NaN input is #NUM!");
    if (ref->branched) {
        a[0] = ref->x[0]; a[2 * numbers] = 2;
        harness_check(invalid_call(module, row->name, a, count), "uncertain branch 2 is #NUM!");
    }
}
/* The reference file has no rows for the inverse of the pressure ratio: invert each pressure ratio row. */
static int pressure_ratio_round_trip(HMODULE module, double gamma, double ratio, double mach) {
    ReplayRow *inverse = find_row("isentropic_mach_from_pressure_ratio_u");
    if (inverse == NULL) { return 0; }
    const double a[4] = {gamma, 0.0, ratio, 1e-3 * ratio};
    const XLOPER12 *actual = call_numbers(module, inverse->name, a, 4);
    int same = cell_is(actual, 0, mach) && actual->val.array.lparray[1].val.num > 0;
    if (same) { ++inverse->valid; }
    return same;
}
static size_t output_index(const char *function, const char *label, const char *output) {
    for (size_t i = 0; i < sizeof output_names / sizeof output_names[0]; ++i) {
        if (strcmp(output_names[i].function, function) == 0 &&
            (strcmp(output_names[i].output, output) == 0 || strcmp(output_names[i].output, label) == 0)) { return output_names[i].index; }
    }
    return 0;
}
/* Fill a row from the numbers of one line: with deviations there are 3n + 2 numbers, without 2n + 1. */
static int parse_row(char **fields, size_t count, const char *shape, RefRow *ref) {
    double numbers[REF_FIELDS] = {0}; size_t m = 0; double squares = 0;
    for (size_t i = 2; i < count; ++i) { if (fields[i][0] != '\0') { numbers[m++] = strtod(fields[i], NULL); } }
    size_t n = real_count(shape); int with_u = m == 3 * n + 2;
    if (!with_u && m != 2 * n + 1) { return 0; }
    ref->n = (unsigned)n; ref->branched = strchr(shape, 'I') != NULL;
    size_t value_at = with_u ? 2 * n : n; ref->expected = numbers[value_at];
    for (size_t i = 0; i < n; ++i) {
        ref->x[i] = numbers[i]; ref->u[i] = with_u ? numbers[n + i] : 1e-3 * fabs(ref->x[i]);
        squares += numbers[value_at + 1 + i] * numbers[value_at + 1 + i] * ref->u[i] * ref->u[i];
    }
    ref->deviation = with_u ? numbers[m - 1] : sqrt(squares);
    ref->branch = strcmp(fields[1], "strong") == 0 || strcmp(fields[1], "sup") == 0 || strcmp(fields[1], "super") == 0 ? 1 : 0;
    return 1;
}
static int check_plain(HMODULE module, ReplayRow *plain, const RefRow *ref) {
    double p[5] = {0}; for (unsigned i = 0; i < ref->n; ++i) { p[i] = ref->x[i]; }
    if (ref->branched) { p[ref->n] = ref->branch; }
    const XLOPER12 *value = call_numbers(module, plain->name, p, (int)ref->n + (ref->branched ? 1 : 0));
    int same = value != NULL && value->xltype == xltypeNum ? near_value(value->val.num, ref->expected)
                                                                       : cell_is(value, ref->index, ref->expected);
    if (same) { invalid_plain(module, plain, ref); ++plain->valid; }
    return same;
}
static int reference_line(HMODULE module, char *line, unsigned *checked) {
    char *fields[REF_FIELDS]; size_t count = split_tabs(line, fields, REF_FIELDS);
    if (count < 5) { return 0; }
    char *colon = strchr(fields[0], ':'); const char *output = "";
    if (colon != NULL) { *colon = '\0'; output = colon + 1; }
    char uncertain_name[160]; (void)snprintf(uncertain_name, sizeof uncertain_name, "%s_u", fields[0]);
    ReplayRow *plain = find_row(fields[0]); ReplayRow *uncertain = find_row(uncertain_name);
    if (uncertain == NULL) { return 1; }
    RefRow ref = {0};
    if (!parse_row(fields, count, uncertain->shape, &ref)) { return 0; }
    tolerance = strstr(fields[0], "max_cone_angle") != NULL ? 1e-4 : 1e-7;
    ref.index = output_index(fields[0], fields[1], output);
    double a[9] = {0};
    for (unsigned i = 0; i < ref.n; ++i) { a[2 * (size_t)i] = ref.x[i]; a[2 * (size_t)i + 1] = ref.u[i]; }
    if (ref.branched) { a[2 * (size_t)ref.n] = ref.branch; }
    const XLOPER12 *actual = call_numbers(module, uncertain_name, a, (int)(2 * ref.n) + (ref.branched ? 1 : 0));
    int same = cell_is(actual, 3 * ref.index, ref.expected) && cell_is(actual, 3 * ref.index + 1, ref.deviation);
    if (!same && actual != NULL && actual->xltype == xltypeMulti) {
        (void)fprintf(stderr, "  expected %.12g and %.12g, got %.12g and %.12g\n", ref.expected, ref.deviation,
                      actual->val.array.lparray[3 * ref.index].val.num, actual->val.array.lparray[3 * ref.index + 1].val.num);
    }
    if (same && plain != NULL && plain->valid == 0) { same = check_plain(module, plain, &ref); }
    if (same && uncertain->valid == 0) { invalid_uncertain(module, uncertain, &ref); }
    if (same && strcmp(fields[0], "isentropic_pressure_ratio") == 0) { same = pressure_ratio_round_trip(module, ref.x[0], ref.expected, ref.x[1]); }
    if (same) { ++uncertain->valid; ++*checked; }
    return same;
}
static void replay_reference(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    harness_check(file != NULL, "open tests/data/uncertain_reference.tsv (run from repository root)");
    if (file == NULL) { return; }
    char line[2048]; unsigned checked = 0; unsigned differences = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#') { continue; }
        char original[2048]; memcpy(original, line, sizeof original);
        size_t length = strlen(line); while (length > 0 && (line[length - 1] == '\n' || line[length - 1] == '\r')) { line[--length] = '\0'; }
        if (!reference_line(module, line, &checked)) {
            if (differences < 10) { (void)fprintf(stderr, "Reference difference: %s", original); }
            ++differences;
        }
    }
    harness_check(ferror(file) == 0, "read reference file"); harness_check(fclose(file) == 0, "close reference file");
    harness_check(differences == 0, "reference differences");
    (void)printf("XLL reference replay: %u rows checked, %u differences\n", checked, differences);
}

/* The nozzle, compression and pipeline functions: replay tests/data/nozzle_reference.tsv, compare the
 * pipeline and compression UDFs with the C library, and give each other new UDF NaN numbers. */
static int nozzle_one(HMODULE module, const char *name, const double *a, int count, const double *want, size_t results) {
    const XLOPER12 *value = call_numbers(module, name, a, count);
    int ok = value != NULL;
    for (size_t i = 0; ok && i < results; ++i) {
        if (results == 1) { ok = value->xltype == xltypeNum && near_value(value->val.num, want[0]); }
        else { ok = cell_is(value, i, want[i]); }
    }
    if (!ok) { (void)fprintf(stderr, "Nozzle replay difference: %s\n", name); harness_record_failure(); }
    ReplayRow *row = find_row(name);
    if (row != NULL && ok) { row->valid = 1; }
    return ok;
}
static void nozzle_line(HMODULE module, const char *tag, const double *v) {
    if (strcmp(tag, "critical") == 0) { (void)nozzle_one(module, "nozzle_critical_pressure_ratio", v, 1, v + 1, 1); }
    else if (strcmp(tag, "choked_param") == 0) { (void)nozzle_one(module, "nozzle_choked_flow_parameter", v, 1, v + 1, 1); }
    else if (strcmp(tag, "param") == 0) { const double a[2] = {v[1], v[0]}; (void)nozzle_one(module, "nozzle_mass_flow_parameter", a, 2, v + 2, 1); }
    else if (strcmp(tag, "ratios") == 0) { const double a[2] = {v[1], v[0]}; (void)nozzle_one(module, "nozzle_pressure_ratios", a, 2, v + 2, 3); }
    else if (strcmp(tag, "cf") == 0) { const double a[3] = {v[1], v[2], v[0]}; (void)nozzle_one(module, "nozzle_thrust_coefficient", a, 3, v + 3, 1); }
    else if (strcmp(tag, "regime") == 0) { const double a[3] = {v[1], v[2], v[0]}; (void)nozzle_one(module, "nozzle_regime", a, 3, v + 3, 1); }
    else if (strcmp(tag, "shock") == 0) { const double a[3] = {v[1], v[2], v[0]}; (void)nozzle_one(module, "nozzle_shock_location", a, 3, v + 3, 4); }
    else if (strcmp(tag, "choked_mdot") == 0) {
        (void)nozzle_one(module, "nozzle_choked_mass_flow", v, 5, v + 5, 1);
        const double a[5] = {v[5], v[1], v[2], v[3], v[4]};
        (void)nozzle_one(module, "nozzle_throat_area_for_mass_flow", a, 5, v, 1);
        const double m[6] = {v[0], 1.0, v[1], v[2], v[3], v[4]};
        (void)nozzle_one(module, "nozzle_mass_flow", m, 6, v + 5, 1);
    }
    else if (strcmp(tag, "discharge") == 0) { (void)nozzle_one(module, "nozzle_discharge_mass_flow", v, 7, v + 7, 2); }
    else if (strcmp(tag, "cstar") == 0) { (void)nozzle_one(module, "nozzle_characteristic_velocity", v, 3, v + 3, 1); }
    else if (strcmp(tag, "isp") == 0) { (void)nozzle_one(module, "nozzle_specific_impulse", v, 2, v + 2, 1); }
    else { harness_check(0, "unknown nozzle row tag"); }
}
static void replay_nozzle(HMODULE module) {
    FILE *file = fopen("tests/data/nozzle_reference.tsv", "r");
    harness_check(file != NULL, "open tests/data/nozzle_reference.tsv");
    if (file == NULL) { return; }
    char line[1024]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        char *fields[16]; size_t count = split_tabs(line, fields, 16);
        double v[16] = {0};
        for (size_t i = 1; i < count; ++i) { v[i - 1] = strtod(fields[i], NULL); }
        nozzle_line(module, fields[0], v); ++rows;
    }
    harness_check(ferror(file) == 0, "read nozzle table"); harness_check(fclose(file) == 0, "close nozzle table");
    harness_check(rows >= 80, "nozzle table has 80 rows or more");
    const double thrust[3] = {0.001, 1.0e6, 1.5};
    (void)nozzle_one(module, "nozzle_thrust", thrust, 3, (const double[]){1500.0}, 1);
}
static void replay_pipeline(HMODULE module) {
    const double in[11] = {0.693, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6, 1.0, 1.0, 1.0e-5, 288.7, 101325.0};
    const rm_comp_pipeline_input input = {in[0], in[1], in[2], in[3], in[4], in[5], in[6], in[7], in[8], in[9], in[10]};
    double all[8] = {0};
    harness_check(rm_comp_pipeline_flow_all(&input, all, NULL) == RM_COMP_OK, "C pipeline_flow_all");
    (void)nozzle_one(module, "pipeline_flow_all", in, 11, all, 8);
    for (int formula = 0; formula < 8; ++formula) {
        double a[13]; memcpy(a, in, sizeof in); a[11] = (double)formula;
        double q = 0; harness_check(rm_comp_pipeline_flow(formula, &input, &q, NULL) == RM_COMP_OK, "C pipeline_flow");
        (void)nozzle_one(module, "pipeline_flow", a, 12, &q, 1);
        a[11] = q; a[12] = (double)formula;
        double p = 0;
        harness_check(rm_comp_pipeline_inlet_pressure(formula, &input, q, &p, NULL) == RM_COMP_OK, "C pipeline_inlet_pressure");
        (void)nozzle_one(module, "pipeline_inlet_pressure", a, 13, &p, 1);
        harness_check(rm_comp_pipeline_outlet_pressure(formula, &input, q, &p, NULL) == RM_COMP_OK, "C pipeline_outlet_pressure");
        (void)nozzle_one(module, "pipeline_outlet_pressure", a, 13, &p, 1);
        harness_check(rm_comp_pipeline_length(formula, &input, q, &p, NULL) == RM_COMP_OK, "C pipeline_length");
        (void)nozzle_one(module, "pipeline_length", a, 13, &p, 1);
        harness_check(rm_comp_pipeline_diameter(formula, &input, q, &p, NULL) == RM_COMP_OK, "C pipeline_diameter");
        (void)nozzle_one(module, "pipeline_diameter", a, 13, &p, 1);
    }
}
static void replay_compression_and_pipe_flow(HMODULE module) {
    double out = 0; const double a[7] = {1.0e5, 1.0e6, 300.0, 1.0};
    harness_check(rm_comp_isothermal_work_compression(a[0], a[1], a[2], a[3], &out, NULL) == RM_COMP_OK, "C isothermal_work_compression");
    (void)nozzle_one(module, "isothermal_work_compression", a, 4, &out, 1);
    const double s[6] = {300.0, 1.4, 1.0e5, 1.0e6, 1.0, 0.78};
    harness_check(rm_comp_isentropic_work_compression(s[0], s[1], s[2], s[3], s[4], s[5], &out, NULL) == RM_COMP_OK, "C isentropic_work_compression");
    (void)nozzle_one(module, "isentropic_work_compression", s, 6, &out, 1);
    const double r[5] = {286.8, 54050.0, 432400.0, 1.4, 0.78};
    harness_check(rm_comp_isentropic_t_rise_compression(r[0], r[1], r[2], r[3], r[4], &out, NULL) == RM_COMP_OK, "C isentropic_t_rise_compression");
    (void)nozzle_one(module, "isentropic_t_rise_compression", r, 5, &out, 1);
    const double k[2] = {1.4, 0.78};
    harness_check(rm_comp_polytropic_exponent(k[0], k[1], &out, NULL) == RM_COMP_OK, "C polytropic_exponent");
    (void)nozzle_one(module, "polytropic_exponent", k, 2, &out, 1);
    const double n[2] = {1.4, out};
    harness_check(rm_comp_polytropic_efficiency_from_exponent(n[0], n[1], &out, NULL) == RM_COMP_OK, "C polytropic_efficiency_from_exponent");
    (void)nozzle_one(module, "polytropic_efficiency_from_exponent", n, 2, &out, 1);
    const double e[3] = {10.0, 1.4, 0.78};
    harness_check(rm_comp_isentropic_efficiency_from_polytropic(e[0], e[1], e[2], &out, NULL) == RM_COMP_OK, "C isentropic_efficiency_from_polytropic");
    (void)nozzle_one(module, "isentropic_efficiency_from_polytropic", e, 3, &out, 1);
    const double f[3] = {10.0, 1.4, out};
    harness_check(rm_comp_polytropic_efficiency_from_isentropic(f[0], f[1], f[2], &out, NULL) == RM_COMP_OK, "C polytropic_efficiency_from_isentropic");
    (void)nozzle_one(module, "polytropic_efficiency_from_isentropic", f, 3, &out, 1);
    const double w[2] = {5000.0, 3.0};
    (void)nozzle_one(module, "compression_power", w, 2, (const double[]){15000.0}, 1);
    const double m[3] = {5000.0, 0.016, 2.0};
    (void)nozzle_one(module, "compression_power_mass", m, 3, (const double[]){625000.0}, 1);
    const double iso[7] = {5.0e5, 100.0, 300.0, 287.05, 0.02, 100.0, 0.05};
    double flux[3] = {0};
    harness_check(rm_comp_isothermal_outlet_pressure(iso[0], iso[1], iso[2], iso[3], iso[4], iso[5], iso[6], &out, NULL) == RM_COMP_OK, "C isothermal_outlet_pressure");
    (void)nozzle_one(module, "isothermal_outlet_pressure", iso, 7, &out, 1);
    const double inl[7] = {out, 100.0, 300.0, 287.05, 0.02, 100.0, 0.05};
    harness_check(rm_comp_isothermal_inlet_pressure(inl[0], inl[1], inl[2], inl[3], inl[4], inl[5], inl[6], &out, NULL) == RM_COMP_OK, "C isothermal_inlet_pressure");
    (void)nozzle_one(module, "isothermal_inlet_pressure", inl, 7, &out, 1);
    const double mf[7] = {5.0e5, 4.5e5, 300.0, 287.05, 0.02, 100.0, 0.05};
    harness_check(rm_comp_isothermal_mass_flux(mf[0], mf[1], mf[2], mf[3], mf[4], mf[5], mf[6], flux, NULL) == RM_COMP_OK, "C isothermal_mass_flux");
    (void)nozzle_one(module, "isothermal_mass_flux", mf, 7, flux, 3);
    const double loss[1] = {40.0};
    harness_check(rm_comp_isothermal_choke_pressure_ratio(loss[0], &out, NULL) == RM_COMP_OK, "C isothermal_choke_pressure_ratio");
    (void)nozzle_one(module, "isothermal_choke_pressure_ratio", loss, 1, &out, 1);
    const double ad[6] = {1.4, 3.0e5, 300.0, 2.5e5, 287.05, 5.0};
    double six[6] = {0};
    harness_check(rm_comp_adiabatic_mass_flux(ad[0], ad[1], ad[2], ad[3], ad[4], ad[5], six, NULL) == RM_COMP_OK, "C adiabatic_mass_flux");
    (void)nozzle_one(module, "adiabatic_mass_flux", ad, 6, six, 6);
    const double vf[4] = {2.0, 287.05, 101325.0, 273.15};
    harness_check(rm_comp_volumetric_flow_at_reference(vf[0], vf[1], vf[2], vf[3], &out, NULL) == RM_COMP_OK, "C volumetric_flow_at_reference");
    (void)nozzle_one(module, "volumetric_flow_at_reference", vf, 4, &out, 1);
}
/* A NaN in each number of a new UDF gives #NUM!. */
static void nan_inputs(HMODULE module) {
    static const char *const names[] = {
        "nozzle_mass_flow_parameter", "nozzle_choked_flow_parameter", "nozzle_mass_flow", "nozzle_choked_mass_flow",
        "nozzle_throat_area_for_mass_flow", "nozzle_critical_pressure_ratio", "nozzle_thrust_coefficient", "nozzle_thrust",
        "nozzle_characteristic_velocity", "nozzle_specific_impulse", "nozzle_discharge_mass_flow", "nozzle_pressure_ratios",
        "nozzle_shock_location", "nozzle_regime", "isothermal_work_compression", "isentropic_work_compression",
        "isentropic_t_rise_compression", "polytropic_exponent", "polytropic_efficiency_from_exponent",
        "isentropic_efficiency_from_polytropic", "polytropic_efficiency_from_isentropic", "compression_power",
        "compression_power_mass", "pipeline_flow", "pipeline_flow_all", "pipeline_inlet_pressure",
        "pipeline_outlet_pressure", "pipeline_length", "pipeline_diameter", "isothermal_choke_pressure_ratio",
        "isothermal_mass_flux", "isothermal_outlet_pressure", "isothermal_inlet_pressure", "adiabatic_mass_flux",
        "volumetric_flow_at_reference"};
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        const ReplayRow *row = find_row(names[i]);
        harness_check(row != NULL, names[i]);
        if (row == NULL) { continue; }
        double a[13]; for (size_t j = 0; j < 13; ++j) { a[j] = NAN; }
        int count = (int)real_count(row->shape) + (strchr(row->shape, 'I') != NULL ? 1 : 0);
        harness_check(invalid_call(module, names[i], a, count), names[i]);
    }
}
void replay(HMODULE module, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    harness_check(file != NULL, "open results file");
    if (file == NULL) { return; }
    char line[1024]; unsigned lines = 0; unsigned skipped = 0; unsigned differences = 0; unsigned doubles = 0; int end = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { harness_check(decimal(line + 4, &end), "END count"); continue; }
        if (strncmp(line, "R\t", 2) != 0) { harness_check(0, "unexpected results line"); continue; }
        ++lines;
        if (strncmp(line, "R\tf64\t", 6) == 0) { ++doubles; }
        char original[1024]; memcpy(original, line, sizeof original);
        if (!replay_line(module, line, &skipped)) {
            if (differences < 10) { (void)fprintf(stderr, "Replay difference: %s", original); }
            ++differences;
        }
    }
    harness_check(ferror(file) == 0, "read results file"); harness_check(fclose(file) == 0, "close results file");
    replay_reference(module, "tests/data/uncertain_reference.tsv");
    replay_nozzle(module); replay_pipeline(module); replay_compression_and_pipe_flow(module); nan_inputs(module);
    harness_check(lines != 0 && end > 0 && lines == (unsigned)end, "results END matches R count"); harness_check(differences == 0, "fixture replay differences");
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) { harness_check(replay_rows[i].valid != 0, replay_rows[i].name); }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total R lines)\n", doubles, skipped, differences, lines);
}

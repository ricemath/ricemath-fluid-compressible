#include "harness.h"
#include "ricemath_fluid_compressible.h"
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
    harness_check(lines != 0 && end > 0 && lines == (unsigned)end, "results END matches R count"); harness_check(differences == 0, "fixture replay differences");
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) { harness_check(replay_rows[i].valid != 0, replay_rows[i].name); }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total R lines)\n", doubles, skipped, differences, lines);
}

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
void check_coverage(void) {
    FILE *header = fopen("capi/include/ricemath_fluid_compressible.h", "r");
    harness_check(header != NULL, "C export header for coverage");
    if (header == NULL) { return; }
    char line[1024]; char name[128];
    while (fgets(line, sizeof line, header) != NULL) {
        if (sscanf(line, "int32_t rm_comp_%127[^ (](double", name) == 1 &&
            strstr(line, "(double") != NULL && strstr(name, "_f32") == NULL) {
            if (find_row(name) == NULL) { (void)fprintf(stderr, "Missing UDF: rm_comp_%s\n", name); harness_check(0, name); }
        }
    }
    harness_check(ferror(header) == 0, "read C export header");
    harness_check(fclose(header) == 0, "close C export header");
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
    harness_check(lines != 0 && end > 0 && lines == (unsigned)end, "results END matches R count"); harness_check(differences == 0, "fixture replay differences");
    for (size_t i = 0; i < sizeof replay_rows / sizeof replay_rows[0]; ++i) { harness_check(replay_rows[i].valid != 0, replay_rows[i].name); }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total R lines)\n", doubles, skipped, differences, lines);
}

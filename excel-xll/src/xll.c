#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_fluid_compressible.h"
#include <string.h>
#include <stdint.h>
#include <stdio.h>
#include "udf_shape.h"
#include "ricemath_fluid_compressible_uncertain.h"
#include "ricemath_fluid_compressible_x28.h" // IWYU pragma: keep
#include "ricemath_fluid_compressible_uncertain_x28.h" // IWYU pragma: keep
#include "ricemath_fluid_compressible_nozzle_pipeline.h" // IWYU pragma: keep
#include "ricemath_fluid_compressible_pipe_flow.h" // IWYU pragma: keep

static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    if (code == RM_COMP_OK) { result.xltype = xltypeNum; result.val.num = value; }
    else {
        int32_t kind = rm_comp_error_kind(code);
        result.xltype = xltypeErr;
        result.val.err = kind == RM_COMP_INVALID_INPUT || kind == RM_COMP_NO_VALUE || kind == RM_COMP_BAD_STD_DEV ? xlerrNum : xlerrValue;
    }
    return &result;
}
/* Branch arguments are doubles in Excel; validate before the integer cast. */
static int branch_code(double value, int32_t *code) {
    if (value != 0 && value != 1) { return 0; }
    *code = (int32_t)value; return 1;
}
static int text(XLOPER12 *value, XCHAR *storage, size_t capacity, const char *source) {
    size_t length = strlen(source);
    if (length > 32767 || length + 1 > capacity) { return 0; }
    storage[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { storage[i + 1] = (XCHAR)(unsigned char)source[i]; }
    value->xltype = xltypeStr; value->val.str = storage; return 1;
}
#define RESULT_CELLS 18
/* A record function gives one row of numbers. */
static XLOPER12 *finish_n(int32_t code, const double *values, size_t count) {
    static _Thread_local XLOPER12 cells[RESULT_CELLS];
    if (code != RM_COMP_OK || count < 2) { return finish(code, values[0]); }
    for (size_t i = 0; i < count && i < RESULT_CELLS; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
/* An uncertain form gives one row: value, std_dev and note text for each result. */
static XLOPER12 *finish_u(int32_t code, const rm_measured_out *values, size_t count) {
    static _Thread_local XLOPER12 cells[RESULT_CELLS];
    static _Thread_local XCHAR notes[RESULT_CELLS / 3][64];
    if (code != RM_COMP_OK) { return finish(code, 0); }
    for (size_t i = 0; i < count && 3 * i + 2 < RESULT_CELLS; ++i) {
        cells[3 * i].xltype = xltypeNum; cells[3 * i].val.num = values[i].value;
        cells[3 * i + 1].xltype = xltypeNum; cells[3 * i + 1].val.num = values[i].std_dev;
        const char *note = values[i].note == 0 ? "" : rm_fluid_compressible_note_text(values[i].note);
        if (note == NULL || !text(&cells[3 * i + 2], notes[i], 64, note)) { (void)text(&cells[3 * i + 2], notes[i], 64, ""); }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)(3 * count); return &result;
}
#define MEASURED(value, deviation) ((rm_measured){(value), (deviation)})
#define PLAIN(name, count, params, ...) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params { \
        double out[count] = {0}; int32_t status = rm_comp_##name(__VA_ARGS__, out, NULL); return finish_n(status, out, count); }
#define PLAIN_BRANCH(name, count, params, ...) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params { \
        double out[count] = {0}; int32_t code = 0; \
        if (!branch_code(branch, &code)) { return finish(RM_COMP_INVALID_INPUT, 0); } \
        int32_t status = rm_comp_##name(__VA_ARGS__, out, NULL); return finish_n(status, out, count); }
#define UNCERTAIN(name, count, params, ...) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params { \
        rm_measured_out out[count] = {{0, 0, 0}}; int32_t status = rm_comp_##name(__VA_ARGS__, out, NULL); return finish_u(status, out, count); }
#define UNCERTAIN_BRANCH(name, count, params, ...) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name params { \
        rm_measured_out out[count] = {{0, 0, 0}}; int32_t code = 0; \
        if (!branch_code(branch, &code)) { return finish(RM_COMP_INVALID_INPUT, 0); } \
        int32_t status = rm_comp_##name(__VA_ARGS__, out, NULL); return finish_u(status, out, count); }
#define UDF_B(name) PLAIN(name, 1, (double a), a)
#define UDF_BB(name) PLAIN(name, 1, (double a, double b), a, b)
#define UDF_BBB(name) PLAIN(name, 1, (double a, double b, double c), a, b, c)
#define UDF_BBBB(name) PLAIN(name, 1, (double a, double b, double c, double d), a, b, c, d)
#define UDF_BBBM2(name) PLAIN(name, 2, (double a, double b, double c), a, b, c)
#define UDF_BBBM3(name) PLAIN(name, 3, (double a, double b, double c), a, b, c)
#define UDF_BBBBM3(name) PLAIN(name, 3, (double a, double b, double c, double d), a, b, c, d)
#define UDF_BBI(name) PLAIN_BRANCH(name, 1, (double a, double b, double branch), a, b, code)
#define UDF_BBBI(name) PLAIN_BRANCH(name, 1, (double a, double b, double c, double branch), a, b, c, code)
#define UDF_BBBIM6(name) PLAIN_BRANCH(name, 6, (double a, double b, double c, double branch), a, b, c, code)
#define UDF_UB(name) UNCERTAIN(name, 1, (double a, double ua), MEASURED(a, ua))
#define UDF_UBB(name) UNCERTAIN(name, 1, (double a, double ua, double b, double ub), MEASURED(a, ua), MEASURED(b, ub))
#define UDF_UBBB(name) UNCERTAIN(name, 1, (double a, double ua, double b, double ub, double c, double uc), \
    MEASURED(a, ua), MEASURED(b, ub), MEASURED(c, uc))
#define UDF_UBBBB(name) UNCERTAIN(name, 1, (double a, double ua, double b, double ub, double c, double uc, double d, double ud), \
    MEASURED(a, ua), MEASURED(b, ub), MEASURED(c, uc), MEASURED(d, ud))
#define UDF_UBBBM2(name) UNCERTAIN(name, 2, (double a, double ua, double b, double ub, double c, double uc), \
    MEASURED(a, ua), MEASURED(b, ub), MEASURED(c, uc))
#define UDF_UBBBM3(name) UNCERTAIN(name, 3, (double a, double ua, double b, double ub, double c, double uc), \
    MEASURED(a, ua), MEASURED(b, ub), MEASURED(c, uc))
#define UDF_UBBBBM3(name) UNCERTAIN(name, 3, (double a, double ua, double b, double ub, double c, double uc, double d, double ud), \
    MEASURED(a, ua), MEASURED(b, ub), MEASURED(c, uc), MEASURED(d, ud))
#define UDF_UBBI(name) UNCERTAIN_BRANCH(name, 1, (double a, double ua, double b, double ub, double branch), \
    MEASURED(a, ua), MEASURED(b, ub), code)
#define UDF_UBBBI(name) UNCERTAIN_BRANCH(name, 1, (double a, double ua, double b, double ub, double c, double uc, double branch), \
    MEASURED(a, ua), MEASURED(b, ub), MEASURED(c, uc), code)
#define UDF_UBBBIM6(name) UNCERTAIN_BRANCH(name, 6, (double a, double ua, double b, double ub, double c, double uc, double branch), \
    MEASURED(a, ua), MEASURED(b, ub), MEASURED(c, uc), code)

/* Nozzle, compression and pipeline functions (udf_list_nozzle_pipeline.h). */
#define A5 double a, double b, double c, double d, double e
#define A6 A5, double f
#define A7 A6, double g
#define UDF_BBBBB(name) PLAIN(name, 1, (A5), a, b, c, d, e)
#define UDF_BBBBBB(name) PLAIN(name, 1, (A6), a, b, c, d, e, f)
#define UDF_BBBBBBB(name) PLAIN(name, 1, (A7), a, b, c, d, e, f, g)
#define UDF_BBBBBBBM2(name) PLAIN(name, 2, (A7), a, b, c, d, e, f, g)
#define UDF_BBBBBBBM3(name) PLAIN(name, 3, (A7), a, b, c, d, e, f, g)
#define UDF_BBBBBBM6(name) PLAIN(name, 6, (A6), a, b, c, d, e, f)
#define UDF_BBM3(name) PLAIN(name, 3, (double a, double b), a, b)
#define UDF_BBBM4(name) PLAIN(name, 4, (double a, double b, double c), a, b, c)
#define UDF_BBBN(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c) { \
        int32_t out = 0; int32_t status = rm_comp_##name(a, b, c, &out, NULL); return finish(status, (double)out); }
/* A pipeline formula code is 0 to 7; it is a double in Excel, so validate before the integer cast. */
static int formula_code(double value, int32_t *code) {
    if (!(value >= 0 && value <= 7) || value != (double)(int32_t)value) { return 0; }
    *code = (int32_t)value; return 1;
}
#define PIPE_NUMBERS double sg, double t_avg, double length, double diameter, double p1, double p2, \
    double z_avg, double efficiency, double viscosity, double t_std, double p_std
#define PIPE_INPUT {sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std}
#define UDF_BBBBBBBBBBBI(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PIPE_NUMBERS, double formula); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PIPE_NUMBERS, double formula) { \
        double out[1] = {0}; int32_t code = 0; const rm_comp_pipeline_input input = PIPE_INPUT; \
        if (!formula_code(formula, &code)) { return finish(RM_COMP_INVALID_INPUT, 0); } \
        int32_t status = rm_comp_##name(code, &input, out, NULL); return finish_n(status, out, 1); }
#define UDF_BBBBBBBBBBBM8(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PIPE_NUMBERS); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PIPE_NUMBERS) { \
        double out[8] = {0}; const rm_comp_pipeline_input input = PIPE_INPUT; \
        int32_t status = rm_comp_##name(&input, out, NULL); return finish_n(status, out, 8); }
#define UDF_BBBBBBBBBBBBI(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PIPE_NUMBERS, double q, double formula); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PIPE_NUMBERS, double q, double formula) { \
        double out[1] = {0}; int32_t code = 0; const rm_comp_pipeline_input input = PIPE_INPUT; \
        if (!formula_code(formula, &code)) { return finish(RM_COMP_INVALID_INPUT, 0); } \
        int32_t status = rm_comp_##name(code, &input, q, out, NULL); return finish_n(status, out, 1); }
#define UDF(name, id, shape, help) UDF_##shape(name)
#include "udf_list.h"
#undef UDF
static int legacy_shape(const char *shape) {
    return strcmp(shape, "B") == 0 || strcmp(shape, "BB") == 0 || strcmp(shape, "BBB") == 0 ||
           strcmp(shape, "BBI") == 0 || strcmp(shape, "BBBI") == 0;
}
/* Argument names and descriptions of a new shape: numbers, then their standard deviations, then the code. */
static void new_names(const char *shape, char *names, size_t capacity, const char **description) {
    int uncertain = strchr(shape, 'U') != NULL; int index = 0; size_t used = 0; names[0] = '\0';
    int count = 0; for (const char *p = shape; *p == 'U' || *p == 'B'; ++p) { count += *p == 'B'; }
    for (int i = 1; i <= count; ++i) {
        int written = snprintf(names + used, capacity - used, uncertain ? "value%d,std_dev%d," : "value%d,", i, i);
        if (written < 0 || (size_t)written >= capacity - used) { break; }
        used += (size_t)written;
        description[index++] = "Input number (see the page for the unit).";
        if (uncertain) { description[index++] = "Standard deviation of the number before it, same unit; zero or more."; }
    }
    if (strchr(shape, 'I') != NULL) {
        if (count >= 11) { (void)snprintf(names + used, capacity - used, "formula,"); description[index++] = "Pipeline formula code: 0 to 7 (no unit)."; }
        else { (void)snprintf(names + used, capacity - used, "branch,"); description[index++] = "Regime or branch code: 0 or 1 (no unit)."; }
    }
    size_t length = strlen(names); if (length > 0) { names[length - 1] = '\0'; }
}
static int register_udf(XLOPER12 *module, const char *symbol, const char *id, const char *shape, const char *help) {
    int arity = udf_arity(shape);
    int branched = strchr(shape, 'I') != NULL;
    char names_text[200]; const char *descriptions[14] = {"First input (no unit); gamma > 1, or Mach for MACH_ANGLE.",
        "Mach, ratio or friction parameter (no unit), or Prandtl-Meyer angle (radians).",
        branched && arity == 3 ? "Regime: 0 subsonic, 1 supersonic (no unit)." : "Angle (radians).",
        "Shock branch: 0 weak, 1 strong (no unit)."};
    const char *names = "gamma,mach,theta,branch";
    if (legacy_shape(shape)) {
        if (arity == 1) { names = "value"; }
        if (arity == 2) { names = "gamma,value"; }
        if (arity == 3) { names = branched ? "gamma,value,regime" : "gamma,mach,angle"; }
    } else { new_names(shape, names_text, sizeof names_text, descriptions); names = names_text; }
    char types[16]; udf_types(types, sizeof types, arity);
    const char *strings[9 + 14] = {symbol, types, id, names, "", "ricemath compressible", "", "", help};
    for (int j = 0; j < arity && j < 14; ++j) { strings[9 + j] = descriptions[j]; }
    XLOPER12 values[23] = {0}; XLOPER12 *args[24] = {module}; XCHAR storage[23][256];
    for (int i = 0; i < 9 + arity; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else if (!text(&values[i], storage[i], 256, strings[i])) { return 0; }
        args[i + 1] = &values[i];
    }
    XLOPER12 registered = {0};
    return callback(xlfRegister, 10 + arity, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof address == sizeof callback, "callback pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    static const struct { const char *symbol; const char *id; const char *shape; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "COMPRESSIBLE." #id, #shape, help},
#include "udf_list.h"
#undef UDF
    };
    int ok = 1;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0] && ok; ++i) {
        ok = register_udf(&module, rows[i].symbol, rows[i].id, rows[i].shape, rows[i].help);
    }
    XLOPER12 *args[] = {&module};
    (void)callback(xlFree, 1, args, NULL);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR description[64];
    result.xltype = xltypeErr; result.val.err = xlerrValue;
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1) {
        (void)text(&result, description, 64, "ricemath compressible");
    }
    return &result;
}

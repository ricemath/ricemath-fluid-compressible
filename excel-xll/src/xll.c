#include "xll_abi.h"
#include <corecrt.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_fluid_compressible.h"
#include <string.h>
#include <stdint.h>

static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    if (code == RM_COMP_OK) { result.xltype = xltypeNum; result.val.num = value; }
    else {
        int32_t kind = rm_comp_error_kind(code);
        result.xltype = xltypeErr;
        result.val.err = kind == RM_COMP_INVALID_INPUT || kind == RM_COMP_NO_VALUE ? xlerrNum : xlerrValue;
    }
    return &result;
}
/* Branch arguments are doubles in Excel; validate before the integer cast. */
static int branch_code(double value, int32_t *code) {
    if (value != 0 && value != 1) { return 0; }
    *code = (int32_t)value; return 1;
}
#define HELPER(shape, signature, ...) \
    typedef int32_t (*Core_##shape) signature; \
    static XLOPER12 *call_##shape(Core_##shape function, double a, double b, double c) { \
        double value = 0; (void)b; (void)c; \
        int32_t status = function(__VA_ARGS__, &value, NULL); return finish(status, value); }
HELPER(B, (double, double *, rm_comp_error_detail *), a)
HELPER(BB, (double, double, double *, rm_comp_error_detail *), a, b)
HELPER(BBB, (double, double, double, double *, rm_comp_error_detail *), a, b, c)
#undef HELPER
#define BRANCHED(shape, signature, ...) \
    typedef int32_t (*Core_##shape) signature; \
    static XLOPER12 *call_##shape(Core_##shape function, double a, double b, double c, double branch) { \
        double value = 0; int32_t code = 0; (void)c; \
        if (!branch_code(branch, &code)) { return finish(RM_COMP_INVALID_INPUT, 0); } \
        int32_t status = function(__VA_ARGS__, code, &value, NULL); return finish(status, value); }
BRANCHED(BBI, (double, double, int32_t, double *, rm_comp_error_detail *), a, b)
BRANCHED(BBBI, (double, double, double, int32_t, double *, rm_comp_error_detail *), a, b, c)
#undef BRANCHED
#define WRAP(name, shape, signature, ...) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name signature; \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name signature { return call_##shape(rm_comp_##name, __VA_ARGS__); }
#define UDF_B(name) WRAP(name, B, (double a), a, 0, 0)
#define UDF_BB(name) WRAP(name, BB, (double a, double b), a, b, 0)
#define UDF_BBB(name) WRAP(name, BBB, (double a, double b, double c), a, b, c)
#define UDF_BBI(name) WRAP(name, BBI, (double a, double b, double branch), a, b, 0, branch)
#define UDF_BBBI(name) WRAP(name, BBBI, (double a, double b, double c, double branch), a, b, c, branch)
#define UDF(name, id, shape, help) UDF_##shape(name)
#include "udf_list.h"
#undef UDF
static int text(XLOPER12 *value, XCHAR *storage, size_t capacity, const char *source) {
    size_t length = strlen(source);
    if (length > 32767 || length + 1 > capacity) { return 0; }
    storage[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { storage[i + 1] = (XCHAR)(unsigned char)source[i]; }
    value->xltype = xltypeStr; value->val.str = storage; return 1;
}
static int register_udf(XLOPER12 *module, const char *symbol, const char *id, const char *shape, const char *help) {
    int arity = (int)strlen(shape);
    int branched = shape[arity - 1] == 'I';
    const char *names = "gamma,mach,theta,branch";
    if (arity == 1) { names = "value"; }
    if (arity == 2) { names = "gamma,value"; }
    if (arity == 3) { names = branched ? "gamma,value,regime" : "gamma,mach,angle"; }
    char types[] = "QBBBB$"; types[arity + 1] = '$'; types[arity + 2] = '\0';
    const char *strings[] = {symbol, types, id, names, "", "ricemath compressible", "", "", help,
        "First input (no unit); gamma > 1, or Mach for MACH_ANGLE.",
        "Mach, ratio or friction parameter (no unit), or Prandtl-Meyer angle (radians).",
        branched && arity == 3 ? "Regime: 0 subsonic, 1 supersonic (no unit)." : "Angle (radians).",
        "Shock branch: 0 weak, 1 strong (no unit)."};
    XLOPER12 values[13] = {0}; XLOPER12 *args[14] = {module}; XCHAR storage[13][256];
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

#include "xll_abi.h"
#include "ricemath_fluid_compressible.h"
#include <string.h>
#include <stdint.h>
#include <stddef.h>

typedef int32_t (*Binary)(double, double, double *, rm_comp_error_detail *);
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *binary(Binary function, double gamma, double mach) {
    double value = 0;
    int32_t code = function(gamma, mach, &value, NULL);
    if (code == RM_COMP_OK) { result.xltype = xltypeNum; result.val.num = value; }
    else {
        int32_t kind = rm_comp_error_kind(code);
        result.xltype = xltypeErr;
        result.val.err = kind == RM_COMP_INVALID_INPUT || kind == RM_COMP_NO_VALUE ? xlerrNum : xlerrValue;
    }
    return &result;
}
#define XLL_CALL WINAPI // NOLINT(misc-include-cleaner): Windows calling convention comes from windows.h.
#define UDF_BB(name) \
    __declspec(dllexport) XLOPER12 *XLL_CALL xll_##name(double gamma, double mach); \
    __declspec(dllexport) XLOPER12 *XLL_CALL xll_##name(double gamma, double mach) { return binary(rm_comp_##name, gamma, mach); } // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
#define UDF(name, id, shape, help) UDF_##shape(name)
#include "udf_list.h"
#undef UDF
#undef UDF_BB
static int text(XLOPER12 *value, XCHAR *storage, size_t capacity, const char *source) { // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    size_t length = strlen(source);
    if (length > 32767 || length + 1 > capacity) { return 0; }
    storage[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { storage[i + 1] = (XCHAR)(unsigned char)source[i]; }
    value->xltype = xltypeStr; value->val.str = storage; return 1;
}
static int register_udf(XLOPER12 *module, const char *symbol, const char *id, const char *help) {
    const char *strings[] = {symbol, "QBB$", id, "gamma,mach", "", "ricemath compressible", "", "", help,
        "Ratio of specific heats (no unit), finite and greater than 1.", "Mach number (no unit), finite and at least 0; area requires greater than 0."};
    XLOPER12 values[11] = {0}; XLOPER12 *args[12] = {module}; XCHAR storage[11][256];
    for (size_t i = 0; i < 11; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else if (!text(&values[i], storage[i], 256, strings[i])) { return 0; }
        args[i + 1] = &values[i];
    }
    XLOPER12 registered = {0};
    return callback(xlfRegister, 12, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    _Static_assert(sizeof address == sizeof callback, "callback pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) if (ok) { ok = register_udf(&module, "xll_" #name, "COMPRESSIBLE." #id, help); }
#include "udf_list.h"
#undef UDF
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

#include "xll_abi.h"
#include "ricemath_fluid_compressible.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <math.h>

_Static_assert(xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002, "Excel special function numbers");
typedef XLOPER12 *(WINAPI *Udf)(double, double); // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
typedef int (WINAPI *AutoOpen)(void);
typedef XLOPER12 *(WINAPI *ManagerInfo)(const XLOPER12 *);
typedef struct { const char *symbol; const char *id; const char *help; unsigned seen; } Row;
#define UDF(name, id, shape, help) {"xll_" #name, "COMPRESSIBLE." #id, help, 0},
static Row rows[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned failures;
static unsigned freed;
static int reject_registration;
static void check(int condition, const char *message) {
    if (!condition) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int equals(const XLOPER12 *value, const char *text) {
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    size_t length = strlen(text); // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    if ((size_t)value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName) {
        check(count == 0, "xlGetName argument count");
        result->xltype = xltypeStr; result->val.str = name; return xlretSuccess;
    }
    if (function == xlFree) { check(count == 1, "xlFree argument count"); ++freed; return xlretSuccess; }
    if (function == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count != 12) { check(0, "unexpected callback"); return 1; }
    check(equals(args[0], "test.xll"), "module name");
    check(equals(args[2], "QBB$"), "thread safe type text");
    check(equals(args[4], "gamma,mach"), "argument names");
    check(args[5]->xltype == xltypeNum && args[5]->val.num == 1, "worksheet function");
    check(equals(args[6], "ricemath compressible"), "category");
    size_t i = 0;
    while (i < sizeof rows / sizeof rows[0] && !equals(args[1], rows[i].symbol)) { ++i; }
    if (i < sizeof rows / sizeof rows[0]) {
        check(equals(args[3], rows[i].id), "Excel function name");
        check(equals(args[9], rows[i].help), "function help"); ++rows[i].seen;
    } else { check(0, "unknown registration"); }
    result->xltype = reject_registration ? xltypeErr : xltypeNum;
    result->val.num = 1; return xlretSuccess;
}
typedef int32_t (*Binary)(double, double, double *, rm_comp_error_detail *);
static uint64_t bits(double value) {
    uint64_t output = 0; memcpy(&output, &value, sizeof output); return output;
}
static void test_udf(HMODULE module, const char *symbol, Binary function) { // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    Udf call; FARPROC address = GetProcAddress(module, symbol); // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    memcpy((void *)&call, (const void *)&address, sizeof call);
    check(call != NULL, symbol);
    if (call == NULL) { return; }
    const double inputs[][2] = {{1.4, 2}, {1.4, 1}, {1.4, 0}, {1, 2}, {1.4, -1}, {NAN, 2}, {1.4, INFINITY}, {1.4, 1e300}};
    for (size_t j = 0; j < sizeof inputs / sizeof inputs[0]; ++j) {
        double expected = 0;
        int32_t status = function(inputs[j][0], inputs[j][1], &expected, NULL);
        const XLOPER12 *actual = call(inputs[j][0], inputs[j][1]);
        if (status == RM_COMP_OK) {
            check(actual->xltype == xltypeNum && bits(actual->val.num) == bits(expected), symbol);
        } else { check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, symbol); }
    }
}
static void test_manager(HMODULE module) {
    ManagerInfo info; FARPROC address = GetProcAddress(module, "xlAddInManagerInfo12"); // NOLINT(misc-include-cleaner): MinGW declarations come from windows.h.
    memcpy((void *)&info, (const void *)&address, sizeof info);
    check(info != NULL, "manager info export");
    if (info == NULL) { return; }
    XLOPER12 action = {0}; action.xltype = xltypeNum; action.val.num = 1;
    check(equals(info(&action), "ricemath compressible"), "manager description");
    action.val.num = 2;
    const XLOPER12 *invalid = info(&action);
    check(invalid->xltype == xltypeErr && invalid->val.err == xlerrValue, "manager invalid action");
    invalid = info(NULL);
    check(invalid->xltype == xltypeErr && invalid->val.err == xlerrValue, "manager null action");
}
static void test_udfs(HMODULE module) {
#define UDF(name, id, shape, help) test_udf(module, "xll_" #name, rm_comp_##name);
#include "udf_list.h"
#undef UDF
}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[32768]; // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 2; } // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    HMODULE module = LoadLibraryW(path); // NOLINT(misc-include-cleaner): MinGW declarations come from the included umbrella headers.
    check(module != NULL, "LoadLibrary");
    if (module == NULL) { return 1; }
    AutoOpen open; AutoOpen close;
    FARPROC address = GetProcAddress(module, "xlAutoOpen"); memcpy((void *)&open, (const void *)&address, sizeof open); // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    address = GetProcAddress(module, "xlAutoClose"); memcpy((void *)&close, (const void *)&address, sizeof close);
    check(open != NULL && close != NULL, "lifecycle exports");
    if (open != NULL && close != NULL) {
        check(open() == 1, "xlAutoOpen");
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1, "registered once"); }
        check(freed == 1, "module name freed"); test_udfs(module); test_manager(module);
        reject_registration = 1; check(open() == 0, "failed registration rejected");
        check(freed == 2, "module name freed on failure"); check(close() == 1, "xlAutoClose");
    }
    check(FreeLibrary(module) != 0, "FreeLibrary"); // NOLINT(misc-include-cleaner): MinGW declarations are provided by the umbrella headers.
    (void)printf("XLL: %zu UDFs checked, %u failures\n", sizeof rows / sizeof rows[0], failures);
    return failures == 0 ? 0 : 1;
}

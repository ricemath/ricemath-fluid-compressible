#include "harness.h"
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_fluid_compressible.h"
#include "ricemath_fluid_compressible_x28.h" // IWYU pragma: keep
#include "ricemath_fluid_compressible_nozzle_pipeline.h" // IWYU pragma: keep
#include "ricemath_fluid_compressible_pipe_flow.h" // IWYU pragma: keep
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include "udf_shape.h"

_Static_assert(xlFree == 0x4000 && xlGetName == 0x4009 && xlCoerce == 0x4002, "Excel special function numbers");
typedef int (WINAPI *AutoOpen)(void);
typedef XLOPER12 *(WINAPI *ManagerInfo)(const XLOPER12 *);
#define UDF(name, id, shape, help) {"xll_" #name, "COMPRESSIBLE." #id, help, #shape, 0},
static Row rows[HARNESS_ROW_COUNT] = {
#include "udf_list.h"
};
#undef UDF
static unsigned failures;
static unsigned freed;
static int reject_registration;
void harness_check(int condition, const char *message) {
    if (!condition) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
void harness_record_failure(void) { ++failures; }
const Row *harness_row(size_t index) { return &rows[index]; }
static void check(int condition, const char *message) { harness_check(condition, message); }
static int equals(const XLOPER12 *value, const char *text) {
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    size_t length = strlen(text);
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
    if (function != xlfRegister || count < 11 || count > 24) { check(0, "unexpected callback"); return 1; }
    check(equals(args[0], "test.xll"), "module name");
    check(args[5]->xltype == xltypeNum && args[5]->val.num == 1, "worksheet function");
    check(equals(args[6], "ricemath compressible"), "category");
    size_t i = 0;
    while (i < sizeof rows / sizeof rows[0] && !equals(args[1], rows[i].symbol)) { ++i; }
    if (i < sizeof rows / sizeof rows[0]) {
        int arity = udf_arity(rows[i].shape);
        char types[16]; udf_types(types, sizeof types, arity);
        check(count == 10 + arity, "registration arity");
        check(equals(args[2], types), "thread safe type text");
        check(args[4]->xltype == xltypeStr && args[4]->val.str[0] != 0, "argument names");
        check(equals(args[3], rows[i].id), "Excel function name");
        check(equals(args[9], rows[i].help), "function help"); ++rows[i].seen;
    } else { check(0, "unknown registration"); }
    result->xltype = reject_registration ? xltypeErr : xltypeNum;
    result->val.num = 1; return xlretSuccess;
}
typedef int32_t (*Binary)(double, double, double *, rm_comp_error_detail *);
uint64_t harness_bits(double value) {
    uint64_t output = 0; memcpy(&output, &value, sizeof output); return output;
}
static uint64_t bits(double value) { return harness_bits(value); }
static void test_udf(HMODULE module, const char *symbol, Binary function) {
    Udf call; FARPROC address = GetProcAddress(module, symbol);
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
        } else { check(actual->xltype == xltypeErr && actual->val.err == (rm_comp_error_kind(status) <= RM_COMP_NO_VALUE ? xlerrNum : xlerrValue), symbol); }
    }
}
static void test_manager(HMODULE module) {
    ManagerInfo info; FARPROC address = GetProcAddress(module, "xlAddInManagerInfo12");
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
#define TEST_BB(name) test_udf(module, "xll_" #name, rm_comp_##name);
#define TEST_B(name)
#define TEST_BBB(name)
#define TEST_BBI(name)
#define TEST_BBBI(name)
#define TEST_BBBB(name)
#define TEST_BBBM2(name)
#define TEST_BBBM3(name)
#define TEST_BBBBM3(name)
#define TEST_BBBIM6(name)
#define TEST_BBBBB(name)
#define TEST_BBBBBB(name)
#define TEST_BBBBBBB(name)
#define TEST_BBBBBBBM2(name)
#define TEST_BBBBBBBM3(name)
#define TEST_BBBBBBM6(name)
#define TEST_BBM3(name)
#define TEST_BBBM4(name)
#define TEST_BBBN(name)
#define TEST_BBBBBBBBBBBI(name)
#define TEST_BBBBBBBBBBBM8(name)
#define TEST_BBBBBBBBBBBBI(name)
#define TEST_UB(name)
#define TEST_UBB(name)
#define TEST_UBBB(name)
#define TEST_UBBBB(name)
#define TEST_UBBI(name)
#define TEST_UBBBI(name)
#define TEST_UBBBM2(name)
#define TEST_UBBBM3(name)
#define TEST_UBBBBM3(name)
#define TEST_UBBBIM6(name)
#define UDF(name, id, shape, help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    check(module != NULL, "LoadLibrary");
    if (module == NULL) { return 1; }
    AutoOpen open; AutoOpen close;
    FARPROC address = GetProcAddress(module, "xlAutoOpen"); memcpy((void *)&open, (const void *)&address, sizeof open);
    address = GetProcAddress(module, "xlAutoClose"); memcpy((void *)&close, (const void *)&address, sizeof close);
    check(open != NULL && close != NULL, "lifecycle exports");
    if (open != NULL && close != NULL) {
        check(open() == 1, "xlAutoOpen");
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(rows[i].seen == 1, "registered once"); }
        check(freed == 1, "module name freed"); test_udfs(module); test_manager(module);
        test_docs(module); check_coverage(); replay(module, argc > 2 ? argv[2] : NULL);
        reject_registration = 1; check(open() == 0, "failed registration rejected");
        check(freed == 2, "module name freed on failure"); check(close() == 1, "xlAutoClose");
    }
    check(FreeLibrary(module) != 0, "FreeLibrary");
    (void)printf("XLL: %u UDFs checked, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}

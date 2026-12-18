#ifndef RICEMATH_XLL_HARNESS_H
#define RICEMATH_XLL_HARNESS_H

#include "xll_abi.h"
#include <minwindef.h>
#include <stddef.h>
#include <stdint.h>

typedef XLOPER12 *(WINAPI *Udf)(double, double);
typedef struct {
    const char *symbol;
    const char *id;
    const char *help;
    const char *shape;
    unsigned seen;
} Row;

#define UDF(name, id, shape, help) HARNESS_UDF_INDEX_##name,
enum {
#include "udf_list.h"
    HARNESS_ROW_COUNT
};
#undef UDF

void harness_check(int condition, const char *message);
uint64_t harness_bits(double value);
unsigned harness_failures(void);
void harness_record_failure(void);
const Row *harness_row(size_t index);

void test_docs(HMODULE module);
void check_coverage(void);
void replay(HMODULE module, const char *path);

#endif

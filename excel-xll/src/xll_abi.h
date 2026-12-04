/* Own interface declarations for 64-bit Windows Excel only. No SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
// IWYU pragma: begin_exports
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
// IWYU pragma: end_exports
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows.
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t boolean;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest Excel union alternative occupies 24 bytes on Win64.
 * The 4-byte type follows at 24; 8-byte alignment rounds 28 up to 32. */
_Static_assert(sizeof(XLOPER12) == 32, "Win64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Win64 XLOPER12 type offset");
_Static_assert(sizeof(XCHAR) == 2, "Excel UTF-16 code unit");
enum {
    xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004,
    xltypeErr = 0x0010, xltypeMulti = 0x0040, xltypeMissing = 0x0080,
    xltypeNil = 0x0100, xltypeInt = 0x0800, xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000, xlerrValue = 15, xlerrNum = 36,
    xlretSuccess = 0, xlSpecial = 0x4000, xlfRegister = 149,
    xlFree = xlSpecial, xlCoerce = 2 | xlSpecial, xlGetName = 9 | xlSpecial
};
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif

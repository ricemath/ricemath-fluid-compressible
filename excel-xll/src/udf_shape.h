/* Shape text of a UDF row: B is a number input, U before B means each number input has a standard
 * deviation after it, I is a regime or branch code, M<n> is the count of results of a record function. */
#ifndef RICEMATH_XLL_UDF_SHAPE_H
#define RICEMATH_XLL_UDF_SHAPE_H
#include <stddef.h>
static inline int udf_arity(const char *shape) {
    int numbers = 0; int branch = 0; int uncertain = 0;
    for (const char *p = shape; *p != '\0'; ++p) {
        if (*p == 'B') { ++numbers; } else if (*p == 'I') { branch = 1; } else if (*p == 'U') { uncertain = 1; }
    }
    return numbers * (uncertain ? 2 : 1) + branch;
}
/* Registration type text: Q result, one B for each argument, $ for thread safe. */
static inline void udf_types(char *types, size_t capacity, int arity) {
    size_t used = 0;
    if (capacity < (size_t)arity + 3) { types[0] = '\0'; return; }
    types[used++] = 'Q';
    for (int i = 0; i < arity; ++i) { types[used++] = 'B'; }
    types[used++] = '$'; types[used] = '\0';
}
#endif

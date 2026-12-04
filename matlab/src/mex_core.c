/*
 * MEX gateway over the C library of ricemath-fluid-compressible.
 * Call: ricemath_fluidcompressible_mex(name, a1, ..., an[, k]) with real arrays a1..an of one
 * class (double or single) and one size, and for some functions a scalar integer code k.
 * Commands: 'version' (text), 'functions' (cell array of the bound names).
 * A C status raises ricemath:fluidcompressible:<kind name> with the detail text.
 */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_fluid_compressible.h"
#include "ricemath_fluidcompressible_mex_table.h"

#define NAME_LEN 96
#define BAD_ARG(msg) mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument", "%s", (msg))

/* One element loop for both classes: (T) is the C type, (CALL) the table member. */
#define RUN_LOOP(T, CALL, ENTRY, PRHS, K, RES) \
    do { \
        const mwSize n_ = mxGetNumberOfElements(RES); \
        T *out_ = (T *)mxGetData(RES); \
        for (mwSize i_ = 0; i_ < n_; i_++) { \
            T a_[RMX_MAX_ARGS] = {0}; \
            for (int j_ = 0; j_ < (ENTRY)->nfloat; j_++) { \
                a_[j_] = ((const T *)mxGetData((PRHS)[1 + j_]))[i_]; \
            } \
            rm_comp_error_detail detail_ = {0}; \
            raise_status((ENTRY)->CALL(a_, (K), &out_[i_], &detail_), &detail_, i_); \
        } \
    } while (0)

static void raise_status(int32_t code, const rm_comp_error_detail *detail, mwSize index)
{
    if (code != 0) {
        char id[NAME_LEN];
        (void)snprintf(id, sizeof id, "ricemath:fluidcompressible:%s", rm_comp_error_kind_name(code));
        mexErrMsgIdAndTxt(id, "%s: %s (element %ld)", detail->field, detail->reason,
                          (long)(index + 1));
    }
}

static bool is_real_float(const mxArray *p)
{
    return mxIsNumeric(p) && !mxIsComplex(p) && (mxIsDouble(p) || mxIsSingle(p));
}

static int32_t read_code(const mxArray *p)
{
    if (!mxIsDouble(p) || mxIsComplex(p) || mxGetNumberOfElements(p) != 1) {
        BAD_ARG("the integer code must be a real scalar");
    }
    const double value = mxGetScalar(p);
    if (!(value >= -1.0e9 && value <= 1.0e9) || (double)(int32_t)value != value) {
        BAD_ARG("the integer code must be an integer value");
    }
    return (int32_t)value;
}

static void compute(const rmx_entry *entry, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    if (nrhs != 1 + entry->nfloat + entry->has_int) {
        BAD_ARG("wrong number of arguments");
    }
    for (int j = 0; j < entry->nfloat; j++) {
        const mxArray *p = prhs[1 + j];
        if (!is_real_float(p) || mxGetClassID(p) != mxGetClassID(prhs[1])
            || mxGetNumberOfElements(p) != mxGetNumberOfElements(prhs[1])) {
            BAD_ARG("inputs must be real arrays of one class and one size");
        }
    }
    const int32_t k = entry->has_int != 0 ? read_code(prhs[nrhs - 1]) : 0;
    const mxClassID cls = mxGetClassID(prhs[1]);
    mxArray *res = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
                                        mxGetDimensions(prhs[1]), cls, mxREAL);
    if (cls == mxSINGLE_CLASS) {
        RUN_LOOP(float, call32, entry, prhs, k, res);
    } else {
        RUN_LOOP(double, call64, entry, prhs, k, res);
    }
    plhs[0] = res;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[NAME_LEN];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0])
        || mxGetString(prhs[0], name, (mwSize)sizeof name) != 0) {
        BAD_ARG("usage: ricemath_fluidcompressible_mex(name, inputs...)");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_comp_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RMX_COUNT);
        for (size_t i = 0; i < RMX_COUNT; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rmx_table[i].name));
        }
        return;
    }
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, name) == 0) {
            compute(&rmx_table[i], nrhs, prhs, plhs);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:fluidcompressible:unknown_function", "unknown function %s", name);
}

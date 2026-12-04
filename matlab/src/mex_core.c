/*
 * MEX gateway over the C library of ricemath-fluid-compressible.
 *
 * Call: ricemath_fluidcompressible_mex(name, a1, ..., an[, k]) with real arrays a1..an of one
 * class (double or single) and one size, and for some functions a scalar integer code k.
 * Commands: 'version' (text), 'functions' (cell array of the bound names).
 * A C status raises ricemath:fluidcompressible:<kind name> with the detail text.
 */
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_fluid_compressible.h"
#include "ricemath_fluidcompressible_mex_table.h"

#define NAME_LEN 96

static const rmx_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, name) == 0) {
            return &rmx_table[i];
        }
    }
    return NULL;
}

static void raise_status(int32_t code, const rm_comp_error_detail *detail, mwSize index)
{
    char id[NAME_LEN];
    (void)snprintf(id, sizeof id, "ricemath:fluidcompressible:%s", rm_comp_error_kind_name(code));
    mexErrMsgIdAndTxt(id, "%s: %s (element %ld)", detail->field, detail->reason,
                      (long)(index + 1));
}

static bool is_real_float(const mxArray *p)
{
    return mxIsNumeric(p) && !mxIsComplex(p) && (mxIsDouble(p) || mxIsSingle(p));
}

static int32_t read_code(const mxArray *p)
{
    if (!mxIsDouble(p) || mxIsComplex(p) || mxGetNumberOfElements(p) != 1) {
        mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument",
                          "the integer code must be a real scalar");
    }
    const double value = mxGetScalar(p);
    if (!(value >= -1.0e9 && value <= 1.0e9) || (double)(int32_t)value != value) {
        mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument",
                          "the integer code must be an integer value");
    }
    return (int32_t)value;
}

static void check_floats(const rmx_entry *entry, const mxArray *prhs[])
{
    for (int j = 0; j < entry->nfloat; j++) {
        const mxArray *p = prhs[1 + j];
        if (!is_real_float(p) || mxGetClassID(p) != mxGetClassID(prhs[1])
            || mxGetNumberOfElements(p) != mxGetNumberOfElements(prhs[1])) {
            mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument",
                              "inputs must be real arrays of one class and one size");
        }
    }
}

static void run64(const rmx_entry *entry, const mxArray *prhs[], int32_t k, mxArray *res)
{
    const mwSize n = mxGetNumberOfElements(res);
    double *out = (double *)mxGetData(res);
    for (mwSize i = 0; i < n; i++) {
        double a[RMX_MAX_ARGS] = {0.0};
        for (int j = 0; j < entry->nfloat; j++) {
            a[j] = ((const double *)mxGetData(prhs[1 + j]))[i];
        }
        rm_comp_error_detail detail = {0};
        const int32_t code = entry->call64(a, k, &out[i], &detail);
        if (code != 0) {
            raise_status(code, &detail, i);
        }
    }
}

static void run32(const rmx_entry *entry, const mxArray *prhs[], int32_t k, mxArray *res)
{
    const mwSize n = mxGetNumberOfElements(res);
    float *out = (float *)mxGetData(res);
    for (mwSize i = 0; i < n; i++) {
        float a[RMX_MAX_ARGS] = {0.0F};
        for (int j = 0; j < entry->nfloat; j++) {
            a[j] = ((const float *)mxGetData(prhs[1 + j]))[i];
        }
        rm_comp_error_detail detail = {0};
        const int32_t code = entry->call32(a, k, &out[i], &detail);
        if (code != 0) {
            raise_status(code, &detail, i);
        }
    }
}

static void compute(const rmx_entry *entry, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    if (nrhs != 1 + entry->nfloat + entry->has_int) {
        mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument",
                          "wrong number of arguments for %s", entry->name);
    }
    check_floats(entry, prhs);
    const int32_t k = entry->has_int != 0 ? read_code(prhs[nrhs - 1]) : 0;
    const mxClassID cls = mxGetClassID(prhs[1]);
    mxArray *res = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
                                        mxGetDimensions(prhs[1]), cls, mxREAL);
    if (cls == mxSINGLE_CLASS) {
        run32(entry, prhs, k, res);
    } else {
        run64(entry, prhs, k, res);
    }
    plhs[0] = res;
}

static void list_functions(mxArray *plhs[])
{
    mxArray *names = mxCreateCellMatrix(1, (mwSize)RMX_COUNT);
    for (size_t i = 0; i < RMX_COUNT; i++) {
        mxSetCell(names, (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    plhs[0] = names;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[NAME_LEN];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0])
        || mxGetString(prhs[0], name, (mwSize)sizeof name) != 0) {
        mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument",
                          "usage: ricemath_fluidcompressible_mex(name, inputs...)");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_comp_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
    } else {
        const rmx_entry *entry = find_entry(name);
        if (entry == NULL) {
            mexErrMsgIdAndTxt("ricemath:fluidcompressible:unknown_function", "unknown function %s",
                              name);
        } else {
            compute(entry, nrhs, prhs, plhs);
        }
    }
}

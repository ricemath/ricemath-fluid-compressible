/* MEX gateway: ricemath_fluidcompressible_mex(name, a1..an[, k]); name 'version' or 'functions'.
 * A C status raises ricemath:fluidcompressible:<kind name> with the detail text. */
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_fluidcompressible_mex_table.h"
#define NAME_LEN 96
#define BAD_ARG(msg) mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument", "%s", (msg))
static void raise_status(int32_t code, const rm_comp_error_detail *detail, size_t index)
{
    if (code != 0) {
        char id[NAME_LEN];
        (void)snprintf(id, sizeof id, "ricemath:fluidcompressible:%s", rm_comp_error_kind_name(code));
        mexErrMsgIdAndTxt(id, "%s: %s (element %zu)", detail->field, detail->reason,
                          index + 1);
    }
}
typedef float rmx_value32;
typedef double rmx_value64;
#define DEFINE_LOOP(BITS) \
    static void loop##BITS(const rmx_entry *entry, const mxArray *prhs[], int32_t k, const mxArray *res) \
    { \
        const size_t n = mxGetNumberOfElements(res); \
        rmx_value##BITS *out = (rmx_value##BITS *)mxGetData(res); \
        for (size_t i = 0; i < n; i++) { \
            rmx_value##BITS a[RMX_MAX_ARGS] = {0}; \
            for (int j = 0; j < entry->nfloat; j++) { \
                a[j] = ((const rmx_value##BITS *)mxGetData(prhs[1 + j]))[i]; \
            } \
            rm_comp_error_detail detail = {0}; \
            raise_status(entry->call##BITS(a, k, &out[i], &detail), &detail, i); \
        } \
    }
DEFINE_LOOP(32)
DEFINE_LOOP(64)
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
        if (mxIsComplex(p) || !(mxIsDouble(p) || mxIsSingle(p))
            || mxGetClassID(p) != mxGetClassID(prhs[1]) || mxGetNumberOfElements(p) != mxGetNumberOfElements(prhs[1])) {
            BAD_ARG("inputs must be real arrays of one class and one size");
        }
    }
    const int32_t k = entry->has_int != 0 ? read_code(prhs[nrhs - 1]) : 0;
    const mxClassID cls = mxGetClassID(prhs[1]);
    mxArray *res = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
                                        mxGetDimensions(prhs[1]), cls, mxREAL);
    if (cls == mxSINGLE_CLASS) {
        loop32(entry, prhs, k, res);
    } else {
        loop64(entry, prhs, k, res);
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

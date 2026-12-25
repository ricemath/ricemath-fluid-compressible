/* MEX gateway: ricemath_fluidcompressible_mex(name, a1..an[, k]); name 'version' or 'functions'.
 * A second output returns error details; one output raises a C status. */
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_fluidcompressible_mex_table.h"
#define NAME_LEN 96
#define BAD_ARG(msg) mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument", "%s", (msg))
static void number_field(mxArray *err, const char *name, uint64_t value)
{
    mxAddField(err, name);
    mxArray *num = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    memcpy(mxGetData(num), &value, sizeof value);
    mxSetField(err, 0, name, num);
}
static mxArray *error_detail(int32_t code, const rm_comp_error_detail *detail)
{
    const char *fields[] = {"status", "kind_name", "message", "position", "field", "reason", "set"};
    mxArray *err = mxCreateStructMatrix(1, 1, 7, fields);
    const char *kind = rm_comp_error_kind_name(code);
    char message[256];
    const int32_t tag = rm_comp_error_kind(code);
    if (tag == RM_COMP_INVALID_INPUT) {
        (void)snprintf(message, sizeof message, "invalid input %s: %s", detail->field, detail->reason);
    } else {
        const char *prefix = kind;
        if (tag == RM_COMP_NO_VALUE) { prefix = "no value"; }
        if (tag == RM_COMP_NO_CONVERGENCE) { prefix = "no convergence"; }
        (void)snprintf(message, sizeof message, "%s: %s", prefix, detail->reason);
    }
    mxSetField(err, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(err, 0, "kind_name", mxCreateString(kind));
    mxSetField(err, 0, "message", mxCreateString(message));
    mxSetField(err, 0, "position", mxCreateDoubleScalar((double)((code >> 8) - 1)));
    mxSetField(err, 0, "field", mxCreateString(detail->field));
    mxSetField(err, 0, "reason", mxCreateString(detail->reason));
    mxSetField(err, 0, "set", mxCreateDoubleScalar((double)detail->set));
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t ints[] = {detail->expected, detail->found, detail->index};
    const double nums[] = {detail->expected_value, detail->found_value};
    for (unsigned int j = 0; j < 5; j++) {
        if ((detail->set & (1u << j)) != 0) {
            if (j < 3) {
                number_field(err, names[j], ints[j]);
            } else {
                mxAddField(err, names[j]);
                mxSetField(err, 0, names[j], mxCreateDoubleScalar(nums[j - 3]));
            }
        }
    }
    return err;
}
typedef float rmx_value32;
typedef double rmx_value64;
#define DEFINE_LOOP(BITS) \
    static mxArray *loop##BITS(const rmx_entry *entry, const mxArray *prhs[], int32_t k, const mxArray *res) \
    { \
        const size_t n = mxGetNumberOfElements(res); \
        const size_t rows = n / (size_t)entry->nout; \
        rmx_value##BITS *out = (rmx_value##BITS *)mxGetData(res); \
        for (size_t i = 0; i < rows; i++) { \
            rmx_value##BITS a[RMX_MAX_ARGS] = {0}; \
            for (int j = 0; j < entry->nfloat; j++) { \
                a[j] = ((const rmx_value##BITS *)mxGetData(prhs[1 + j]))[i]; \
            } \
            rm_comp_error_detail detail = {0}; \
            rmx_value##BITS buf[RMX_MAX_OUT] = {0}; \
            const int32_t code = entry->call##BITS(a, k, buf, &detail); \
            if (code != 0) { return error_detail(code, &detail); } \
            for (int j = 0; j < entry->nout; j++) { out[(size_t)j * rows + i] = buf[j]; } \
        } \
        return mxCreateDoubleMatrix(0, 0, mxREAL); \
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
static void compute(const rmx_entry *entry, int nlhs, int nrhs, const mxArray *prhs[], mxArray *plhs[])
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
    mxArray *res = entry->nout > 1
        ? mxCreateNumericMatrix((mwSize)mxGetNumberOfElements(prhs[1]), (mwSize)entry->nout, cls,
                                mxREAL)
        : mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]), mxGetDimensions(prhs[1]), cls, mxREAL);
    mxArray *err = cls == mxSINGLE_CLASS ? loop32(entry, prhs, k, res) : loop64(entry, prhs, k, res);
    if (!mxIsEmpty(err)) {
        mxDestroyArray(res);
        res = mxCreateDoubleMatrix(0, 0, mxREAL);
        if (nlhs < 2) {
            char id[NAME_LEN];
            char message[256];
            char kind[NAME_LEN];
            mxGetString(mxGetField(err, 0, "kind_name"), kind, (mwSize)sizeof kind);
            mxGetString(mxGetField(err, 0, "message"), message, (mwSize)sizeof message);
            (void)snprintf(id, sizeof id, "ricemath:fluidcompressible:%.60s", kind);
            mxDestroyArray(err);
            mxDestroyArray(res);
            mexErrMsgIdAndTxt(id, "%s", message);
            return;
        }
    }
    plhs[0] = res;
    if (nlhs == 2) { plhs[1] = err; } else { mxDestroyArray(err); }
}
static const rmx_uentry *find_measured(const mxArray *p)
{
    char name[NAME_LEN];
    if (!mxIsChar(p) || mxGetString(p, name, (mwSize)sizeof name) != 0) {
        BAD_ARG("the function name must be text");
    }
    for (size_t i = 0; i < RMX_UCOUNT; i++) {
        if (strcmp(rmx_utable[i].name, name) == 0) { return &rmx_utable[i]; }
    }
    mexErrMsgIdAndTxt("ricemath:fluidcompressible:invalid_argument",
                      "%s does not accept measured inputs", name);
    return &rmx_utable[0];
}
static void measured_error(int32_t code, const rm_comp_error_detail *detail)
{
    const char *kind = rm_fluid_compressible_u_status_name(code);
    char id[NAME_LEN];
    const int32_t pos = (code >> 8) - 1;
    (void)snprintf(id, sizeof id, "ricemath:fluidcompressible:%.60s", kind);
    if ((code & 255) == RM_COMP_BAD_STD_DEV) {
        mexErrMsgIdAndTxt(id, "bad std_dev at input %d: %s", (int)pos + 1, detail->reason);
    } else if ((code & 255) == RM_COMP_INVALID_INPUT) {
        mexErrMsgIdAndTxt(id, "invalid input %s: %s", detail->field, detail->reason);
    }
    mexErrMsgIdAndTxt(id, "%s: %s", kind, detail->reason);
}
/* mex('measured', name, values, std_devs[, k]) -> [value std_dev note gradient...] */
static void measured(int nlhs, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    const rmx_uentry *entry = find_measured(prhs[1]);
    const int n = entry->nfloat;
    if (nlhs > 1 || nrhs != 4 + entry->has_int) { BAD_ARG("wrong number of arguments"); }
    for (int j = 2; j < 4; j++) {
        if (!mxIsDouble(prhs[j]) || mxIsComplex(prhs[j]) || mxGetNumberOfElements(prhs[j]) != (size_t)n) {
            BAD_ARG("measured values must be real double vectors, one element per input");
        }
    }
    const int32_t k = entry->has_int != 0 ? read_code(prhs[4]) : 0;
    rm_measured_out res = {0.0, 0.0, 0};
    double grad[RMX_MAX_ARGS] = {0};
    rm_comp_error_detail detail = {0};
    const int32_t code = entry->call(mxGetPr(prhs[2]), mxGetPr(prhs[3]), k, &res, grad, &detail);
    if (code != 0) { measured_error(code, &detail); }
    plhs[0] = mxCreateDoubleMatrix(1, (mwSize)n + 3U, mxREAL);
    double *row = mxGetPr(plhs[0]);
    row[0] = res.value;
    row[1] = res.std_dev;
    row[2] = (double)res.note;
    for (int j = 0; j < n; j++) { row[3 + j] = grad[j]; }
}
/* mex('measured_args', name) -> comma-separated names of the real inputs */
static void measured_args(int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    if (nrhs != 2) { BAD_ARG("wrong number of arguments"); }
    plhs[0] = mxCreateString(find_measured(prhs[1])->args);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[NAME_LEN];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0])
        || mxGetString(prhs[0], name, (mwSize)sizeof name) != 0) {
        BAD_ARG("usage: ricemath_fluidcompressible_mex(name, inputs...)");
    }
    if (nlhs == 2) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_comp_version());
        return;
    }
    if (strcmp(name, "measured") == 0) {
        measured(nlhs, nrhs, prhs, plhs);
        return;
    }
    if (strcmp(name, "measured_args") == 0) {
        measured_args(nrhs, prhs, plhs);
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
            if (nlhs == 2) { mxDestroyArray(plhs[1]); }
            compute(&rmx_table[i], nlhs, nrhs, prhs, plhs);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:fluidcompressible:unknown_function", "unknown function %s", name);
}

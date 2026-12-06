/* Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_physstats.h"
#include <stdbool.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
typedef struct {
    const char *name;
    int inputs;
    int outputs;
    unsigned int counts;
    bool count_output;
    const char *fields[5];
    int32_t (*call)(const double *, double *, bool, RmPhysstatsErrorDetail *);
} Binding;
#include "ricemath_physstats_mex_table.h"
static void invalid(const char *text)
{
    mexErrMsgIdAndTxt("ricemath:physstats:invalid_input", "%s", text);
}
static void check_inputs(const Binding *binding, int nrhs, const mxArray *prhs[])
{
    if (nrhs != binding->inputs + 2 || !mxIsLogicalScalar(prhs[1])) {
        invalid("Incorrect argument count or precision flag");
    }
    for (int j = 2; j < nrhs; ++j) {
        if (!mxIsDouble(prhs[j]) || mxIsComplex(prhs[j]) || mxIsSparse(prhs[j])) {
            invalid("Gateway requires full real double arrays");
        }
        if (mxGetNumberOfDimensions(prhs[j]) != mxGetNumberOfDimensions(prhs[2])) {
            invalid("Gateway requires matching shapes");
        }
        for (mwSize k = 0; k < mxGetNumberOfDimensions(prhs[2]); ++k) {
            if (mxGetDimensions(prhs[j])[k] != mxGetDimensions(prhs[2])[k]) {
                invalid("Gateway requires matching shapes");
            }
        }
    }
}
static void write_value(const mxArray *out, size_t index, double value)
{
    if (mxIsSingle(out)) {
        float *data = mxGetData(out);
        data[index] = (float)value;
    } else if (mxIsUint32(out)) {
        uint32_t *data = mxGetData(out);
        data[index] = (uint32_t)value;
    } else {
        mxGetPr(out)[index] = value;
    }
}
static mxArray *error_detail(int32_t code, const RmPhysstatsErrorDetail *detail)
{
    const char *fields[] = {"status", "kind_name", "message", "code", "set", "field", "reason"};
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double reals[] = {detail->expected_value, detail->found_value};
    mxArray *result = mxCreateStructMatrix(1, 1, 7, fields);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_physstats_error_kind_name(code)));
    mxSetField(result, 0, "message", mxCreateString(""));
    mxSetField(result, 0, "code", mxCreateDoubleScalar((double)detail->code));
    mxArray *mask = mxCreateNumericMatrix(1, 1, mxUINT32_CLASS, mxREAL);
    *(uint32_t *)mxGetData(mask) = detail->set;
    mxSetField(result, 0, "set", mask);
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    for (unsigned int j = 0; j < 5; ++j) {
        if ((detail->set & (1U << j)) == 0U) { continue; }
        mxArray *value;
        if (j < 3) {
            value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            *(uint64_t *)mxGetData(value) = integers[j];
        } else {
            value = mxCreateDoubleScalar(reals[j - 3]);
        }
        const int field = mxAddField(result, numbers[j]);
        mxSetFieldByNumber(result, 0, field, value);
    }
    return result;
}
static mxArray *failed_call(int32_t code, const RmPhysstatsErrorDetail *detail,
    mxArray **error_out, mxArray **outputs, int length)
{
    for (int j = 0; j < length; ++j) { mxDestroyArray(outputs[j]); }
    if (error_out != NULL) {
        mxDestroyArray(*error_out);
        *error_out = error_detail(code, detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    char identifier[96];
    (void)snprintf(identifier, sizeof(identifier), "ricemath:physstats:%s",
        rm_physstats_error_kind_name(code));
    if (rm_physstats_error_kind(code) == RM_PHYSSTATS_INVALID_INPUT) {
        mexErrMsgIdAndTxt(identifier, "invalid input %s: %s", detail->field, detail->reason);
    }
    if (rm_physstats_error_kind(code) == RM_PHYSSTATS_NO_VALUE) {
        mexErrMsgIdAndTxt(identifier, "no value: %s", detail->reason);
    }
    mexErrMsgIdAndTxt(identifier, "%s: %s: %s", rm_physstats_error_kind_name(code),
        detail->field, detail->reason);
    return NULL;
}
static mxArray *evaluate(const Binding *binding, const mxArray *prhs[], mxArray **error_out)
{
    const bool single = mxIsLogicalScalarTrue(prhs[1]);
    mxClassID type = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    if (binding->count_output) { type = mxUINT32_CLASS; }
    mxArray *outputs[5] = {NULL};
    for (int j = 0; j < binding->outputs; ++j) {
        outputs[j] = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[2]),
            mxGetDimensions(prhs[2]), type, mxREAL);
    }
    for (size_t i = 0; i < mxGetNumberOfElements(prhs[2]); ++i) {
        double args[5] = {0};
        double values[5] = {0};
        RmPhysstatsErrorDetail detail = {0};
        for (int j = 0; j < binding->inputs; ++j) {
            args[j] = mxGetPr(prhs[j + 2])[i];
            if ((binding->counts & (1U << (unsigned int)j)) != 0U &&
                (!isfinite(args[j]) || args[j] < 0 || args[j] > UINT32_MAX ||
                 floor(args[j]) != args[j])) {
                invalid("Counts must be integers in uint32 range");
            }
        }
        const int32_t code = binding->call(args, values, single, &detail);
        if (code != 0) {
            return failed_call(code, &detail, error_out, outputs, binding->outputs);
        }
        for (int j = 0; j < binding->outputs; ++j) { write_value(outputs[j], i, values[j]); }
    }
    if (binding->outputs == 1) { return outputs[0]; }
    const char *fields[5] = {NULL};
    for (int j = 0; j < binding->outputs; ++j) { fields[j] = binding->fields[j]; }
    mxArray *result = mxCreateStructMatrix(1, 1, binding->outputs, fields);
    for (int j = 0; j < binding->outputs; ++j) {
        mxSetFieldByNumber(result, 0, j, outputs[j]);
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected function name"); }
    const mwSize length = sizeof(bindings) / sizeof(bindings[0]);
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_physstats_version());
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(length, 1);
        for (mwSize j = 0; j < length; ++j) {
            mxSetCell(plhs[0], j, mxCreateString(bindings[j].name));
        }
        return;
    }
    for (mwSize j = 0; j < length; ++j) {
        if (strcmp(name, bindings[j].name) == 0) {
            check_inputs(&bindings[j], nrhs, prhs);
            if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
            plhs[0] = evaluate(&bindings[j], prhs, nlhs > 1 ? &plhs[1] : NULL);
            return;
        }
    }
    invalid("Unknown function");
}

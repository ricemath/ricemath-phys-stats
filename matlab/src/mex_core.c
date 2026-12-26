/* Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_phys_stats_uncertain.h"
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
typedef struct {
    const char *name;
    int counts;
    int reals;
    int outputs;
    const char *names[8];
    int32_t (*call)(const double *, const double *, const double *, rm_measured_out *, double *,
        RmPhysstatsErrorDetail *);
} MeasuredBinding;
#include "ricemath_physstats_mex_table.h"
#include "ricemath_physstats_mex_measured.h"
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
    int32_t absent_code = 0;
    RmPhysstatsErrorDetail absent_detail = {0};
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
        if (rm_physstats_error_kind(code) == RM_PHYSSTATS_ABSENT_LIMIT) {
            /* A limit that does not exist: the value is NaN and the kind says absent_limit. */
            absent_code = code;
            absent_detail = detail;
        } else if (code != 0) {
            return failed_call(code, &detail, error_out, outputs, binding->outputs);
        }
        for (int j = 0; j < binding->outputs; ++j) { write_value(outputs[j], i, values[j]); }
    }
    if (absent_code != 0 && error_out != NULL) {
        mxDestroyArray(*error_out);
        *error_out = error_detail(absent_code, &absent_detail);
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
static bool plain_double(const mxArray *item)
{
    return mxIsDouble(item) && !mxIsComplex(item) && !mxIsSparse(item) && !mxIsStruct(item);
}
static void invalid_input(const char *name, const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:physstats:invalid_input", "invalid input %s: %s", name, reason);
}
/* Read one measured input: a plain real double scalar or a scalar struct with value and std_dev. */
static void read_measured(const char *name, const mxArray *item, double *value, double *dev)
{
    *dev = 0.0;
    if (mxIsStruct(item)) {
        if (mxGetNumberOfElements(item) != 1) {
            invalid_input(name, "a struct array is not accepted; pass one scalar struct");
        }
        if (mxGetNumberOfFields(item) != 2) {
            invalid_input(name, "a record needs exactly the fields value and std_dev");
        }
        const mxArray *v = mxGetField(item, 0, "value");
        const mxArray *s = mxGetField(item, 0, "std_dev");
        if (v == NULL || s == NULL) {
            invalid_input(name, "a record needs exactly the fields value and std_dev");
        }
        if (!plain_double(v) || mxGetNumberOfElements(v) != 1) {
            invalid_input(name, "value must be a real double scalar");
        }
        if (!plain_double(s) || mxGetNumberOfElements(s) != 1) {
            invalid_input("std_dev", "std_dev must be a real double scalar");
        }
        *value = mxGetScalar(v);
        *dev = mxGetScalar(s);
        if (!isfinite(*dev) || *dev < 0.0) {
            invalid_input("std_dev", "std_dev must be finite and 0 or more");
        }
        return;
    }
    if (!plain_double(item) || mxGetNumberOfElements(item) != 1) {
        invalid_input(name, "a measured call needs real double scalars or scalar structs");
    }
    *value = mxGetScalar(item);
}
/* Copy a row-major rows-by-cols block into a MATLAB (column-major) matrix. */
static mxArray *measured_matrix(int rows, int cols, const double *data)
{
    mxArray *out = mxCreateDoubleMatrix((mwSize)rows, (mwSize)cols, mxREAL);
    for (int r = 0; r < rows; ++r) {
        for (int c = 0; c < cols; ++c) {
            mxGetPr(out)[r + rows * c] = data[r * cols + c];
        }
    }
    return out;
}
static void read_counts(const MeasuredBinding *binding, const mxArray *prhs[], double *counts)
{
    for (int j = 0; j < binding->counts; ++j) {
        const mxArray *item = prhs[j + 2];
        if (!plain_double(item) || mxGetNumberOfElements(item) != 1) {
            invalid_input(binding->names[j], "a count must be a plain real double scalar");
        }
        counts[j] = mxGetScalar(item);
        if (!isfinite(counts[j]) || counts[j] < 0 || counts[j] > UINT32_MAX ||
            floor(counts[j]) != counts[j]) {
            invalid("Counts must be integers in uint32 range");
        }
    }
}
static void warn_near_limit(const MeasuredBinding *binding, int position, bool *warned)
{
    if (position < 1 || position > binding->reals || warned[position - 1]) { return; }
    warned[position - 1] = true;
    mexWarnMsgIdAndTxt("ricemath:physstats:near_limit",
        "near_limit: %s: the two-standard-deviation interval leaves its range or "
        "reaches a corner; the result is complete",
        binding->names[binding->counts + position - 1]);
}
typedef struct {
    double val[5];
    double std[5];
    double gr[40];
} MeasuredResult;
static void collect_output(const MeasuredBinding *binding, const rm_measured_out *out,
    const double *grad, int o, MeasuredResult *res, mxArray *lost)
{
    const int reals = binding->reals;
    res->val[o] = out->value;
    res->std[o] = out->std_dev;
    for (int j = 0; j < reals; ++j) { res->gr[o * reals + j] = grad[o * reals + j]; }
    mxSetCell(lost, (mwSize)o, mxCreateString(""));
    if ((out->note & 255) != RM_PHYS_STATS_NOTE_UNAVAILABLE) { return; }
    res->val[o] = NAN;
    res->std[o] = NAN;
    for (int j = 0; j < reals; ++j) { res->gr[o * reals + j] = NAN; }
    mxDestroyArray(mxGetCell(lost, (mwSize)o));
    mxSetCell(lost, (mwSize)o, mxCreateString(rm_phys_stats_note_text(out->note)));
}
static mxArray *evaluate_measured(const MeasuredBinding *binding, int nrhs, const mxArray *prhs[],
    mxArray **error_out)
{
    if (nrhs != binding->counts + binding->reals + 2) {
        invalid("Incorrect argument count for a measured call");
    }
    double counts[4] = {0};
    double values[8] = {0};
    double devs[8] = {0};
    read_counts(binding, prhs, counts);
    for (int j = 0; j < binding->reals; ++j) {
        read_measured(binding->names[binding->counts + j], prhs[binding->counts + j + 2],
            &values[j], &devs[j]);
    }
    rm_measured_out out[5];
    double grad[40] = {0};
    RmPhysstatsErrorDetail detail = {0};
    memset(out, 0, sizeof(out));
    const int32_t code = binding->call(counts, values, devs, out, grad, &detail);
    if (code != 0) {
        return failed_call(code, &detail, error_out, NULL, 0);
    }
    const int k = binding->outputs;
    MeasuredResult res = {{0}, {0}, {0}};
    mxArray *lost = mxCreateCellMatrix(1, (mwSize)k);
    bool warned[8] = {false};
    for (int o = 0; o < k; ++o) {
        collect_output(binding, &out[o], grad, o, &res, lost);
        if ((out[o].note & 255) == RM_PHYS_STATS_NOTE_NEAR_LIMIT) {
            warn_near_limit(binding, out[o].note >> 8, warned);
        }
    }
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(result, 0, "value", measured_matrix(1, k, res.val));
    mxSetField(result, 0, "std_dev", measured_matrix(1, k, res.std));
    mxSetField(result, 0, "gradient", measured_matrix(k, binding->reals, res.gr));
    mxSetField(result, 0, "unavailable", lost);
    if (error_out != NULL) {
        mxDestroyArray(*error_out);
        *error_out = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return result;
}
static bool has_measured_argument(int nrhs, const mxArray *prhs[])
{
    for (int a = 2; a < nrhs; ++a) {
        if (!mxIsDouble(prhs[a]) || mxIsStruct(prhs[a])) { return true; }
    }
    return false;
}
static void run_measured(const char *name, int nlhs, mxArray *plhs[], int nrhs,
    const mxArray *prhs[])
{
    const mwSize measured_length = sizeof(measured_bindings) / sizeof(measured_bindings[0]);
    for (mwSize m = 0; m < measured_length; ++m) {
        if (strcmp(name, measured_bindings[m].name) == 0) {
            if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
            plhs[0] = evaluate_measured(&measured_bindings[m], nrhs, prhs,
                nlhs > 1 ? &plhs[1] : NULL);
            return;
        }
    }
    invalid("This function has no measured form");
}
static void run_plain(const Binding *binding, int nlhs, mxArray *plhs[], int nrhs,
    const mxArray *prhs[])
{
    check_inputs(binding, nrhs, prhs);
    if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    plhs[0] = evaluate(binding, prhs, nlhs > 1 ? &plhs[1] : NULL);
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
        if (strcmp(name, bindings[j].name) != 0) { continue; }
        if (has_measured_argument(nrhs, prhs)) {
            run_measured(name, nlhs, plhs, nrhs, prhs);
        } else {
            run_plain(&bindings[j], nlhs, plhs, nrhs, prhs);
        }
        return;
    }
    invalid("Unknown function");
}

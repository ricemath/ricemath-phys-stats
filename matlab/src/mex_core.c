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
typedef struct {
    const char *name;
    const char *kinds;
    int outputs;
    const char *inputs[4];
} VectorBinding;
#include "ricemath_physstats_mex_table.h"
#include "ricemath_physstats_mex_measured.h"
#include "ricemath_physstats_mex_vector.h"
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
static void read_args(const Binding *binding, const mxArray *prhs[], size_t i, double *args)
{
    for (int j = 0; j < binding->inputs; ++j) {
        args[j] = mxGetPr(prhs[j + 2])[i];
        if ((binding->counts & (1U << (unsigned int)j)) != 0U &&
            (!isfinite(args[j]) || args[j] < 0 || args[j] > UINT32_MAX ||
             floor(args[j]) != args[j])) {
            invalid("Counts must be integers in uint32 range");
        }
    }
}
static mxArray *pack_outputs(const Binding *binding, mxArray **outputs)
{
    if (binding->outputs == 1) { return outputs[0]; }
    const char *fields[5] = {NULL};
    for (int j = 0; j < binding->outputs; ++j) { fields[j] = binding->fields[j]; }
    mxArray *result = mxCreateStructMatrix(1, 1, binding->outputs, fields);
    for (int j = 0; j < binding->outputs; ++j) { mxSetFieldByNumber(result, 0, j, outputs[j]); }
    return result;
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
        read_args(binding, prhs, i, args);
        const int32_t code = binding->call(args, values, single, &detail);
        const bool absent = rm_physstats_error_kind(code) == RM_PHYSSTATS_ABSENT_LIMIT;
        if (absent) {
            /* A limit that does not exist: the value is NaN and the kind says absent_limit. */
            absent_code = code;
            absent_detail = detail;
        }
        if (code != 0 && !absent) {
            return failed_call(code, &detail, error_out, outputs, binding->outputs);
        }
        for (int j = 0; j < binding->outputs; ++j) { write_value(outputs[j], i, values[j]); }
    }
    if (absent_code != 0 && error_out != NULL) {
        mxDestroyArray(*error_out);
        *error_out = error_detail(absent_code, &absent_detail);
    }
    return pack_outputs(binding, outputs);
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
/* Vector calls (Cash functions). The length is the length of the first vector; counts are
 * whole numbers from 0 to 4294967295. The adapters copy counts into uint32_t buffers. */
static uint32_t *to_counts(const double *v, size_t n)
{
    uint32_t *out = mxCalloc(n + 1U, sizeof(uint32_t));
    if (v == NULL) { return out; }
    for (size_t i = 0; i < n; ++i) { out[i] = (uint32_t)v[i]; }
    return out;
}

static bool whole_count(double v)
{
    return v >= 0.0 && v <= 4294967295.0 && floor(v) == v;
}

static int32_t vector_call(const char *name, const double *const *in, size_t n, double *out,
    RmPhysstatsErrorDetail *detail)
{
    int32_t code = 0;
    if (strcmp(name, "cstat_expected") == 0) {
        double pair[2] = {0};
        code = rm_physstats_cstat_expected(in[0], n, &pair, detail);
        out[0] = pair[0];
        out[1] = pair[1];
        return code;
    }
    uint32_t *first = to_counts(in[0], n);
    if (strcmp(name, "cash") == 0) {
        double value = 0.0;
        code = rm_physstats_cash(first, in[1], n, &value, detail);
        out[0] = value;
    } else if (strcmp(name, "cstat") == 0) {
        double value = 0.0;
        code = rm_physstats_cstat(first, in[1], n, &value, detail);
        out[0] = value;
    } else {
        uint32_t *second = to_counts(in[1], n);
        double value = 0.0;
        const double tau = (in[3] != NULL) ? in[3][0] : 0.0;
        code = rm_physstats_wstat(first, second, in[2], n, tau, &value, detail);
        out[0] = value;
        mxFree(second);
    }
    mxFree(first);
    return code;
}

static void check_vector_flag(const VectorBinding *binding, int nrhs, const mxArray *prhs[])
{
    const size_t inputs = strlen(binding->kinds);
    if (inputs > 4U) { invalid("Too many inputs for a vector call"); }
    if (nrhs != (int)inputs + 2 || !mxIsLogicalScalar(prhs[1])) {
        invalid("Expected a logical single flag and the inputs");
    }
    if (mxIsLogicalScalarTrue(prhs[1])) {
        invalid_input(binding->name, "vector calls are double precision only");
    }
}

static void check_counts(const char *label, const double *v, size_t count)
{
    for (size_t i = 0; v != NULL && i < count; ++i) {
        if (!whole_count(v[i])) {
            invalid_input(label, "a count must be a whole number from 0 to 4294967295");
        }
    }
}

/* Fills in[] and scalars[] from the inputs and returns the common vector length. */
static size_t gather_vector_inputs(const VectorBinding *binding, const mxArray *prhs[],
    const double *in[], double scalars[])
{
    const size_t inputs = strlen(binding->kinds);
    size_t n = 0;
    bool have_length = false;
    for (size_t j = 0; j < inputs && j < 4U; ++j) {
        const mxArray *item = prhs[j + 2];
        const char *label = binding->inputs[j];
        if (binding->kinds[j] == 'S') {
            if (!plain_double(item) || mxGetNumberOfElements(item) != 1) {
                invalid_input(label, "a real double scalar is needed");
            }
            scalars[j] = mxGetScalar(item);
            in[j] = &scalars[j];
            continue;
        }
        if (!plain_double(item)) { invalid_input(label, "a real double vector is needed"); }
        const size_t count = mxGetNumberOfElements(item);
        if (!have_length) {
            n = count;
            have_length = true;
        } else if (count != n) {
            invalid_input(label, "vectors must have the same length");
        }
        in[j] = mxGetPr(item);
        if (binding->kinds[j] == 'U') { check_counts(label, in[j], count); }
    }
    return n;
}

/* Writes the 1 x outputs result row, and an empty second output when asked for. */
static void store_vector_output(const VectorBinding *binding, int nlhs, mxArray *plhs[],
    const double out[2])
{
    plhs[0] = mxCreateDoubleMatrix(1, (mwSize)binding->outputs, mxREAL);
    double *dst = mxGetPr(plhs[0]);
    for (int j = 0; dst != NULL && j < binding->outputs; ++j) { dst[j] = out[j]; }
    if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
}

static void run_vector(const VectorBinding *binding, int nlhs, mxArray *plhs[], int nrhs,
    const mxArray *prhs[])
{
    check_vector_flag(binding, nrhs, prhs);
    const double *in[4] = {NULL, NULL, NULL, NULL};
    double scalars[4] = {0.0, 0.0, 0.0, 0.0};
    const size_t n = gather_vector_inputs(binding, prhs, in, scalars);
    double out[2] = {0.0, 0.0};
    RmPhysstatsErrorDetail detail = {0};
    const int32_t code = vector_call(binding->name, in, n, out, &detail);
    if (code != 0) { (void)failed_call(code, &detail, NULL, NULL, 0); }
    store_vector_output(binding, nlhs, plhs, out);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected function name"); }
    const mwSize length = sizeof(bindings) / sizeof(bindings[0]);
    const size_t vector_length = sizeof(vector_bindings) / sizeof(vector_bindings[0]);
    for (size_t v = 0; v < vector_length; ++v) {
        if (strcmp(name, vector_bindings[v].name) == 0) {
            run_vector(&vector_bindings[v], nlhs, plhs, nrhs, prhs);
            return;
        }
    }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_physstats_version());
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        const mwSize vector_count = (mwSize)(sizeof(vector_bindings) / sizeof(vector_bindings[0]));
        plhs[0] = mxCreateCellMatrix(length + vector_count, 1);
        for (mwSize j = 0; j < length; ++j) {
            mxSetCell(plhs[0], j, mxCreateString(bindings[j].name));
        }
        for (mwSize v = 0; v < vector_count; ++v) {
            mxSetCell(plhs[0], length + v, mxCreateString(vector_bindings[v].name));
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

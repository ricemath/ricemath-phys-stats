#include <math.h>
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_physstats.h"
#include <string.h>
#include <stdint.h>
#include "ricemath_phys_stats_uncertain.h"
#include <minwindef.h>
#include <libloaderapi.h>

static XllCallback callback;
static _Thread_local XLOPER12 output;
static _Thread_local XLOPER12 cells[5];
/* One value is a number; more values are a one-row array without xlbitDLLFree. */
static XLOPER12 *finish(int32_t code, const double *values, int32_t count) {
    if (rm_physstats_error_kind(code) == RM_PHYSSTATS_ABSENT_LIMIT) {
        /* A limit that does not exist is the Excel error #N/A in its cell; the other cell is a number. */
        for (int32_t i = 0; i < count; ++i) {
            cells[i] = (XLOPER12){.xltype = xltypeNum, .val.num = values[i]};
            if (isnan(values[i])) { cells[i] = (XLOPER12){.xltype = xltypeErr, .val.err = xlerrNA}; }
        }
        output = (XLOPER12){.xltype = xltypeMulti, .val.array = {.lparray = cells, .rows = 1, .columns = count}};
    } else if (code != RM_PHYSSTATS_OK) {
        int32_t kind = rm_physstats_error_kind(code);
        output = (XLOPER12){.xltype = xltypeErr};
        output.val.err = (kind == RM_PHYSSTATS_INVALID_INPUT || kind == RM_PHYSSTATS_NO_VALUE) ? xlerrNum : xlerrValue;
    } else if (count == 1) {
        output = (XLOPER12){.xltype = xltypeNum, .val.num = values[0]};
    } else {
        for (int32_t i = 0; i < count; ++i) { cells[i] = (XLOPER12){.xltype = xltypeNum, .val.num = values[i]}; }
        output = (XLOPER12){.xltype = xltypeMulti, .val.array = {.lparray = cells, .rows = 1, .columns = count}};
    }
    return &output;
}
#define PARAMS(n) CAT(PARAMS_, n)
#define PARAMS_1 double a
#define PARAMS_2 double a, double b
#define PARAMS_3 double a, double b, double c
#define PARAMS_4 double a, double b, double c, double d
#define PARAMS_5 double a, double b, double c, double d, double e
#define PARAMS_8 double a, double b, double c, double d, double e, double f, double g, double h
#define INITS(n) CAT(INITS_, n)
#define INITS_1 a
#define INITS_2 a, b
#define INITS_3 a, b, c
#define INITS_4 a, b, c, d
#define INITS_5 a, b, c, d, e
#define INITS_8 a, b, c, d, e, f, g, h
#define DEFINE(fn, n, out) \
    __declspec(dllexport) XLOPER12 *xll_##fn(PARAMS(n)); \
    XLOPER12 *xll_##fn(PARAMS(n)) { \
        const double in[] = {INITS(n)}; double res[5] = {0}; \
        int32_t code = ref_##fn(in, res); return finish(code, res, CAT(OUTN_, out)); }
#define UDF(fn, id, args, out, help) UDF_REF(fn, args, out) DEFINE(fn, CAT(N_, args), out)
#include "udf_list.h"
#undef UDF
#include "udf_u_shapes.h"
static _Thread_local XLOPER12 ucells[15];
static _Thread_local XCHAR unotes[5][64];
/* One row of three cells for each output: value, std_dev, note. An output that is not available
 * has #N/A in the first two cells and the reason in the note cell. Without an output: an error. */
static int32_t error_u(int32_t code) {
    int32_t kind = code & 255;
    if (kind == RM_PHYSSTATS_INVALID_INPUT || kind == RM_PHYSSTATS_NO_VALUE || kind == RM_PHYS_STATS_BAD_STD_DEV) { return xlerrNum; }
    if (kind == RM_PHYS_STATS_UNAVAILABLE || code == 0) { return xlerrNA; }
    return xlerrValue;
}
static int32_t shown_u(const rm_measured_out *o, int32_t count) {
    int32_t shown = 0;
    for (int32_t i = 0; i < count; ++i) { shown += (o[i].note & 255) != RM_PHYS_STATS_NOTE_UNAVAILABLE; }
    return shown;
}
static XLOPER12 *finish_u(int32_t code, const rm_measured_out *o, int32_t count) {
    if (code != RM_PHYSSTATS_OK || shown_u(o, count) == 0) {
        output = (XLOPER12){.xltype = xltypeErr};
        output.val.err = error_u(code);
        return &output;
    }
    for (size_t i = 0; i < (size_t)count; ++i) {
        const char *text = o[i].note == 0 ? "" : rm_phys_stats_note_text(o[i].note);
        size_t length = strlen(text);
        if (length > 63) { length = 63; }
        unotes[i][0] = (XCHAR)length;
        for (size_t j = 0; j < length; ++j) { unotes[i][j + 1] = (XCHAR)(unsigned char)text[j]; }
        XLOPER12 *row = &ucells[3 * i];
        if ((o[i].note & 255) == RM_PHYS_STATS_NOTE_UNAVAILABLE) {
            row[0] = (XLOPER12){.xltype = xltypeErr, .val.err = xlerrNA};
            row[1] = row[0];
        } else {
            row[0] = (XLOPER12){.xltype = xltypeNum, .val.num = o[i].value};
            row[1] = (XLOPER12){.xltype = xltypeNum, .val.num = o[i].std_dev};
        }
        row[2] = (XLOPER12){.xltype = xltypeStr, .val.str = unotes[i]};
    }
    output = (XLOPER12){.xltype = xltypeMulti, .val.array = {.lparray = ucells, .rows = count, .columns = 3}};
    return &output;
}
#define DEFINE_U(fn, nc, nr, nt, nout) \
    __declspec(dllexport) XLOPER12 *xll_##fn##_u(CAT(PARAMSU_, nt)); \
    XLOPER12 *xll_##fn##_u(CAT(PARAMSU_, nt)) { \
        const double in[] = {CAT(INITSU_, nt)}; rm_measured_out res[5]; \
        memset(res, 0, sizeof(res)); \
        int32_t code = refu_##fn(in, in + (nt), res); return finish_u(code, res, nout); }
#define UDFU(fn, id, nc, nr, nt, nout, help) UDFU_REF(fn, nc, nr, nout) DEFINE_U(fn, nc, nr, nt, nout)
#include "udf_u_list.h"
#undef UDFU
/* Excel strings have a length prefix and at most 255 characters. Version text is ASCII. */
__declspec(dllexport) XLOPER12 *xll_version(void);
XLOPER12 *xll_version(void) {
    static _Thread_local XCHAR text[256];
    const char *version = rm_physstats_version();
    size_t length = strlen(version);
    if (length > 255) { length = 255; }
    text[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { text[i + 1] = (XCHAR)(unsigned char)version[i]; }
    output = (XLOPER12){.xltype = xltypeStr, .val.str = text};
    return &output;
}
static const char *const registration[][9] = {
    {"xll_version", "Q$", "PHYSSTATS.VERSION", "", NULL, "ricemath physstats", "", "", "C library version as text; no arguments."},
#define UDF(fn, id, args, out, help) \
    {"xll_" #fn, CAT(TYPE_, CAT(N_, args)), "PHYSSTATS." #id, CAT(ARGS_, CAT(N_, args)), NULL, "ricemath physstats", "", "", help},
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, nc, nr, nt, nout, help) \
    {"xll_" #fn "_u", CAT(TYPEU_, nt), "PHYSSTATS." #id, CAT(ARGSU_, nt), NULL, "ricemath physstats", "", "", help},
#include "udf_u_list.h"
#undef UDFU
};
static int register_row(XLOPER12 *module, const char *const *row) {
    XCHAR strings[9][256] = {{0}};
    XLOPER12 values[9] = {0};
    XLOPER12 *args[10] = {module};
    for (size_t i = 0; i < 9; ++i) {
        args[i + 1] = &values[i];
        if (row[i] == NULL) { values[i].xltype = xltypeNum; values[i].val.num = 1; continue; }
        size_t length = strlen(row[i]);
        if (length > 255) { return 0; }
        strings[i][0] = (XCHAR)length;
        for (size_t j = 0; j < length; ++j) { strings[i][j + 1] = (XCHAR)(unsigned char)row[i][j]; }
        values[i].xltype = xltypeStr; values[i].val.str = strings[i];
    }
    XLOPER12 result = {0};
    return callback(xlfRegister, 10, args, &result) == xlretSuccess && result.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(registration) / sizeof(registration[0]); ++i) {
        if (register_row(&module, registration[i]) == 0) { ok = 0; break; }
    }
    XLOPER12 *args[] = {&module};
    if (callback(xlFree, 1, args, NULL) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {18, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'p', 'h', 'y', 's', 's', 't', 'a', 't', 's'};
    if (action != NULL && ((action->xltype == xltypeInt && action->val.w == 1) ||
        (action->xltype == xltypeNum && action->val.num == 1))) {
        output = (XLOPER12){.xltype = xltypeStr, .val.str = name}; return &output;
    }
    output = (XLOPER12){.xltype = xltypeErr, .val.err = xlerrValue}; return &output;
}

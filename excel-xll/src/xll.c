#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_physstats.h"
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>

static XllCallback callback;
static _Thread_local XLOPER12 output;
static XLOPER12 *finish(int32_t code, double value) {
    output = (XLOPER12){.xltype = xltypeNum, .val.num = value};
    if (code != RM_PHYSSTATS_OK) {
        int32_t kind = rm_physstats_error_kind(code);
        output.xltype = xltypeErr;
        output.val.err = (kind == RM_PHYSSTATS_INVALID_INPUT || kind == RM_PHYSSTATS_NO_VALUE) ? xlerrNum : xlerrValue;
    }
    return &output;
}
#define DEFINE_D1(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a); \
    XLOPER12 *xll_##fn(double a) { double value = 0; int32_t code = rm_physstats_##fn(a, &value, NULL); return finish(code, value); }
#define DEFINE_D2(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b); \
    XLOPER12 *xll_##fn(double a, double b) { double value = 0; int32_t code = rm_physstats_##fn(a, b, &value, NULL); return finish(code, value); }
#define DEFINE_D3(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b, double c); \
    XLOPER12 *xll_##fn(double a, double b, double c) { double value = 0; int32_t code = rm_physstats_##fn(a, b, c, &value, NULL); return finish(code, value); }
#define UDF(fn, id, shape, help) DEFINE_##shape(fn)
#include "udf_list.h"
#undef UDF
#define TYPE_D1 "QB$"
#define TYPE_D2 "QBB$"
#define TYPE_D3 "QBBB$"
#define ARGS_D1 "z"
#define ARGS_D2 "s,b"
#define ARGS_D3 "s,b,sigma_b"
static const char *const registration[][9] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "PHYSSTATS." #id, ARGS_##shape, NULL, "ricemath physstats", "", "", help},
#include "udf_list.h"
#undef UDF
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

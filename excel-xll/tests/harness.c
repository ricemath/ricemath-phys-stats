#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_physstats.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <winnt.h>

#define TYPE_D1 "QB$"
#define TYPE_D2 "QBB$"
#define TYPE_D3 "QBBB$"
static const struct { const char *proc; const char *type; const char *name; } rows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "PHYSSTATS." #id},
#include "udf_list.h"
#undef UDF
};
static unsigned seen[sizeof(rows) / sizeof(rows[0])];
static int failures;
static int free_calls;
static int reject_registration;
static void check(int ok, const char *message) {
    if (ok == 0) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int text_is(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName) {
        result->xltype = xltypeStr; result->val.str = name; return xlretSuccess;
    }
    if (function == xlFree) { ++free_calls; return xlretSuccess; }
    if (function == xlCoerce && count >= 1 && args != NULL && args[0] != NULL) {
        *result = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count != 10 || args == NULL) { return 1; }
    if (reject_registration != 0) { return 1; }
    int found = 0;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (text_is(args[1], rows[i].proc) != 0) {
            ++seen[i]; found = 1;
            check(text_is(args[0], "test.xll"), "module name");
            check(text_is(args[2], rows[i].type), "thread safe type text");
            check(text_is(args[3], rows[i].name), "Excel name");
            check(text_is(args[6], "ricemath physstats"), "category");
            check(args[9] != NULL && args[9]->xltype == xltypeStr, "function help");
        }
    }
    check(found, "known registration");
    result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
}
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name);
    check(address != NULL, name); return address;
}
static void check_result(const XLOPER12 *result, double expected, int invalid) {
    check(result != NULL, "non-null result");
    if (result == NULL) { return; }
    if (invalid != 0) {
        check(result->xltype == xltypeErr && result->val.err == xlerrNum, "invalid input #NUM!");
    } else {
        check(result->xltype == xltypeNum, "numeric result");
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &result->val.num, sizeof(actual_bits));
        memcpy(&expected_bits, &expected, sizeof(expected_bits));
        check(actual_bits == expected_bits, "C result bits");
    }
}
#define TEST_D1(fn) do { \
    XLOPER12 *(*call)(double) = NULL; FARPROC address = symbol(module, "xll_" #fn); \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    if (call != NULL) { double expected = 0; \
        check(rm_physstats_##fn(1, &expected, NULL) == 0, "C valid"); \
        check_result(call(1), expected, 0); check_result(call(NAN), 0, 1); } \
} while (0)
#define TEST_D2(fn) do { \
    XLOPER12 *(*call)(double, double) = NULL; FARPROC address = symbol(module, "xll_" #fn); \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    if (call != NULL) { double expected = 0; \
        check(rm_physstats_##fn(5, 10, &expected, NULL) == 0, "C valid"); \
        check_result(call(5, 10), expected, 0); check_result(call(-1, 10), 0, 1); } \
} while (0)
#define TEST_D3(fn) do { \
    XLOPER12 *(*call)(double, double, double) = NULL; FARPROC address = symbol(module, "xll_" #fn); \
    memcpy((void *)&call, (const void *)&address, sizeof(call)); \
    if (call != NULL) { double expected = 0; \
        check(rm_physstats_##fn(5, 10, 2, &expected, NULL) == 0, "C valid"); \
        check_result(call(5, 10, 2), expected, 0); check_result(call(5, 10, -1), 0, 1); } \
} while (0)
static void check_lifecycle(HMODULE module) {
    int (WINAPI *close_addin)(void) = NULL;
    XLOPER12 *(WINAPI *info)(const XLOPER12 *) = NULL;
    FARPROC close_address = symbol(module, "xlAutoClose");
    FARPROC info_address = symbol(module, "xlAddInManagerInfo12");
    memcpy((void *)&close_addin, (const void *)&close_address, sizeof(close_addin));
    memcpy((void *)&info, (const void *)&info_address, sizeof(info));
    if (info != NULL) {
        XLOPER12 action = {.xltype = xltypeInt, .val.w = 1};
        check(text_is(info(&action), "ricemath physstats"), "add-in manager name");
        const XLOPER12 *result = info(NULL);
        check(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrValue, "manager invalid action");
    }
    if (close_addin != NULL) { check(close_addin() == 1, "xlAutoClose"); }
}
int main(int argc, char **argv) {
    check(rm_physstats_version() != NULL, "C library version");
    if (argc < 2) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    DWORD load_error = GetLastError();
    check(module != NULL, "load XLL");
    if (module == NULL) {
        (void)fprintf(stderr, "LoadLibraryW failed for %s (Windows error %lu)\n", argv[1], load_error);
        return 1;
    }
    int (WINAPI *open_addin)(void) = NULL;
    FARPROC open_address = symbol(module, "xlAutoOpen");
    memcpy((void *)&open_addin, (const void *)&open_address, sizeof(open_addin));
    if (open_addin != NULL) {
        reject_registration = 1; check(open_addin() == 0, "failed registration rejects open");
        reject_registration = 0; check(open_addin() == 1, "xlAutoOpen");
    }
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { check(seen[i] == 1, "registered once"); }
    check(free_calls == 2, "free module name on success and failure");
#define UDF(fn, id, shape, help) TEST_##shape(fn);
#include "udf_list.h"
#undef UDF
    check_lifecycle(module);
    check(FreeLibrary(module) != 0, "unload XLL");
    (void)printf("XLL: %u registrations, valid bits and invalid inputs; %d failures\n", (unsigned)(sizeof(rows) / sizeof(rows[0])), failures);
    return failures == 0 ? 0 : 1;
}

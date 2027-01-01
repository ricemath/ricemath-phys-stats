#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_physstats.h"
#include <limits.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <winnt.h>
#include "ricemath_phys_stats_uncertain.h"

#define UDF(fn, id, args, out, help) UDF_REF(fn, args, out)
#include "udf_list.h"
#undef UDF
#include "udf_u_shapes.h"
#define UDFU(fn, id, nc, nr, nt, nout, help) UDFU_REF(fn, nc, nr, nout)
#include "udf_u_list.h"
#undef UDFU
typedef int32_t (*reference_fn)(const double *, double *);
typedef int32_t (*reference_u_fn)(const double *, const double *, rm_measured_out *);
static const struct {
    const char *proc; const char *type; const char *name;
    size_t nargs; unsigned counts; int outputs; reference_fn reference; const char *c_name;
} rows[] = {
#define UDF(fn, id, args, out, help) \
    {"xll_" #fn, CAT(TYPE_, CAT(N_, args)), "PHYSSTATS." #id, CAT(N_, args), CAT(M_, args), CAT(OUTN_, out), ref_##fn, #fn},
#include "udf_list.h"
#undef UDF
};
static const struct {
    const char *proc; const char *type; const char *name;
    size_t nt; size_t nc; int outputs; reference_u_fn reference; const char *c_name;
} urows[] = {
#define UDFU(fn, id, nc, nr, nt, nout, help) \
    {"xll_" #fn "_u", CAT(TYPEU_, nt), "PHYSSTATS." #id, nt, nc, nout, refu_##fn, #fn},
#include "udf_u_list.h"
#undef UDFU
};
/* One valid input per UDF, by C name. */
static const struct { const char *name; double a[8]; } samples[] = {
    {"asimov_discovery_z", {5, 10}}, {"asimov_discovery_z_unc", {5, 10, 2}}, {"asimov_exclusion_z", {5, 10}},
    {"normal_sf", {1}}, {"normal_cdf", {1}}, {"z_from_p", {0.05}},
    {"p_value_from_q", {4}}, {"p_value_q_tilde", {4, 1}}, {"cls_from_q", {2, 9}},
    {"expected_cls_limit", {1, 0.95, 0}}, {"gross_vitells_p_global", {9, 2, 1}}, {"trials_factor", {9, 2, 1}},
    {"sidak_p_global", {0.01, 10}}, {"li_ma_z", {10, 5, 0.5}}, {"onoff_profile_b", {10, 5, 2, 3}},
    {"onoff_q", {10, 5, 2, 3}}, {"onoff_p_bi", {10, 5, 2}}, {"onoff_z_bi", {10, 5, 2}}, {"poisson_pmf", {3, 2.5}}, {"poisson_cdf", {3, 2.5}}, {"poisson_sf", {3, 2.5}},
    {"cls_values", {5, 3, 4}}, {"cls_upper_limit", {5, 3, 0.95}}, {"cls_expected_limits", {3, 0.95}},
    {"discovery_p_value", {10, 3}}, {"lr_discovery_z", {10, 3}}, {"discovery_count", {3, 3}},
    {"fc_acceptance", {2, 3, 0.9}}, {"fc_interval", {5, 2, 0.9, 0.05, 20}},
    {"upper_limit", {3, 0.9}}, {"lower_limit", {3, 0.9}}, {"central_interval", {3, 0.9}},
    {"beta_cdf", {0.5, 2, 3}}, {"beta_quantile", {0.5, 2, 3}}, {"fraction_interval_bayes", {3, 10, 0.9, 1, 1}},
    {"fraction_median_bayes", {3, 10, 1, 1}}, {"fraction_interval_exact", {3, 10, 0.9}},
    {"fraction_interval_wilson", {3, 10, 0.9}},
    {"fc_gauss_acceptance", {1, 0.9}}, {"fc_gauss_interval", {1, 0.9}},
    {"fc_gauss_interval_sigma", {1, 2, 0.9}},
    {"count_ratio_interval", {5, 2, 1, 1, 0.9, 0, 1, 1}}, {"hardness_ratio_interval", {5, 2, 1, 1, 0.9, 0, 1, 1}},
};
static unsigned seen[sizeof(rows) / sizeof(rows[0])];
static unsigned seen_u[sizeof(urows) / sizeof(urows[0])];
static unsigned seen_version;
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
    if (text_is(args[1], "xll_version")) {
        ++seen_version; found = 1;
        check(text_is(args[2], "Q$"), "version thread safe type text");
        check(text_is(args[3], "PHYSSTATS.VERSION"), "version Excel name");
        check(text_is(args[4], ""), "version has no arguments");
    }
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
    for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) {
        if (text_is(args[1], urows[i].proc) != 0) {
            ++seen_u[i]; found = 1;
            check(text_is(args[0], "test.xll"), "module name");
            check(text_is(args[2], urows[i].type), "thread safe type text of a _U UDF");
            check(text_is(args[3], urows[i].name), "Excel name of a _U UDF");
            check(args[9] != NULL && args[9]->xltype == xltypeStr, "function help of a _U UDF");
        }
    }
    check(found, "known registration");
    result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
}
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name);
    check(address != NULL, name); return address;
}
#include "replay.h"
#include "gaps.h"
#include "docs.h"
#include "uncertain.h"
static void test_replay_decimal(void) {
    long value = -1;
    check(parse_decimal("0", INT_MAX, &value) && value == 0, "decimal zero");
    check(parse_decimal("2147483647", INT_MAX, &value) && value == INT_MAX, "decimal INT_MAX");
    const char *invalid[] = {"", "x", "1x", "-1", "+1", " 1", "1 ", "2147483648", "999999999999999999999999999999"};
    for (size_t i = 0; i < sizeof(invalid) / sizeof(invalid[0]); ++i) {
        value = -1;
        check(parse_decimal(invalid[i], INT_MAX, &value) == 0 && value == -1, "invalid decimal preserves output");
    }
    check(parse_decimal("30", 29, &value) == 0, "decimal exceeds field maximum");
}

static void check_invalid(FARPROC address, size_t row, const double *sample, size_t position, double value) {
    double bad[8] = {0};
    memcpy(bad, sample, sizeof(bad));
    bad[position] = value;
    check(result_matches(invoke(address, rows[row].nargs, bad), RM_PHYSSTATS_INVALID_INPUT, bad, 1), "invalid input #NUM!");
}
static void test_row(HMODULE module, size_t row) {
    FARPROC address = symbol(module, rows[row].proc);
    const double *sample = NULL;
    for (size_t i = 0; i < sizeof(samples) / sizeof(samples[0]); ++i) {
        if (strcmp(samples[i].name, rows[row].c_name) == 0) { sample = samples[i].a; }
    }
    check(sample != NULL, "valid input for the UDF");
    if (address == NULL || sample == NULL) { return; }
    double expected[8] = {0};
    check(rows[row].reference(sample, expected) == 0, "C valid");
    check(result_matches(invoke(address, rows[row].nargs, sample), 0, expected, rows[row].outputs), "C result bits");
    check_invalid(address, row, sample, 0, NAN);
    if (strcmp(rows[row].c_name, "count_ratio_interval") == 0) {
        /* b is 0 with the exact method: the upper limit does not exist and its cell is #N/A. */
        const double absent[8] = {5, 0, 1, 1, 0.9, 0, 1, 1};
        const XLOPER12 *result = invoke(address, rows[row].nargs, absent);
        check(result != NULL && result->xltype == xltypeMulti && result->val.array.columns == 2, "absent limit is an array");
        if (result != NULL && result->xltype == xltypeMulti && result->val.array.columns == 2) {
            check(result->val.array.lparray[0].xltype == xltypeNum, "absent limit keeps the lower number");
            check(result->val.array.lparray[1].xltype == xltypeErr && result->val.array.lparray[1].val.err == xlerrNA, "absent limit is #N/A");
        }
    }
    for (size_t k = 0; k < rows[row].nargs; ++k) {
        if (((rows[row].counts >> k) & 1U) != 0U) { check_invalid(address, row, sample, k, 1.5); check_invalid(address, row, sample, k, -1); }
    }
}
/* Ratio and integer forms belong to the separate XLL number-form task.
 * Match a registered plain function so an unrelated export still fails coverage. */
static int deferred_number_form(const char *name) {
    const char *endings[] = {"_ratio", "_i64"};
    const size_t length = strlen(name);
    for (size_t i = 0; i < sizeof(endings) / sizeof(endings[0]); ++i) {
        const size_t suffix = strlen(endings[i]);
        if (length <= suffix || strcmp(name + length - suffix, endings[i]) != 0) { continue; }
        for (size_t row = 0; row < sizeof(rows) / sizeof(rows[0]); ++row) {
            if (strlen(rows[row].c_name) == length - suffix &&
                strncmp(name, rows[row].c_name, length - suffix) == 0) { return 1; }
        }
    }
    return 0;
}
static void test_number_form_coverage(void) {
    check(deferred_number_form("asimov_discovery_z_ratio"), "registered ratio form is deferred");
    check(deferred_number_form("normal_sf_i64"), "registered integer form is deferred");
    check(deferred_number_form("count_ratio_interval_ratio"), "ratio in plain name is retained");
    check(!deferred_number_form("unknown_ratio"), "unknown ratio export still requires coverage");
    check(!deferred_number_form("unknown_i64"), "unknown integer export still requires coverage");
    check(!deferred_number_form("normal_sf"), "plain export still requires coverage");
    check(!deferred_number_form("normal_sf_ratio_extra"), "only an ending is deferred");
    check(!deferred_number_form("_ratio"), "empty plain name still requires coverage");
}
/* Every plain scalar C export of the header needs a UDF row; a missing one is named. */
static void check_exports(const char *path) {
    FILE *file = fopen(path, "r");
    check(file != NULL, "C header readable");
    if (file == NULL) { return; }
    char line[1024]; const char prefix[] = "int32_t rm_physstats_";
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, prefix, sizeof(prefix) - 1) != 0) { continue; }
        char *name = line + sizeof(prefix) - 1;
        name[strcspn(name, "(")] = '\0';
        size_t length = strlen(name);
        /* The four array functions take ranges of counts; the XLL passes scalar arguments only. */
        int array_function = strcmp(name, "cash") == 0 || strcmp(name, "cstat") == 0 ||
                             strcmp(name, "cstat_expected") == 0 || strcmp(name, "wstat") == 0;
        if (array_function || deferred_number_form(name) || strcmp(name, "error_kind") == 0 || (length > 4 && strcmp(name + length - 4, "_f32") == 0)) { continue; }
        int found = 0;
        for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { found |= strcmp(rows[i].c_name, name) == 0; }
        if (found == 0) { (void)fprintf(stderr, "C export without a UDF row: %s\n", name); }
        check(found, "C export has a UDF row");
    }
    (void)fclose(file);
}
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
    test_number_form_coverage();
    test_replay_decimal();
    test_docs_comparison();
    check(rm_physstats_version() != NULL, "C library version");
    if (argc < 4) { return 2; }
    char header[4096];
    if (snprintf(header, sizeof(header), "%s/../../capi/include/ricemath_physstats.h", argv[3]) >= (int)sizeof(header)) { return 2; }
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
    for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) { check(seen_u[i] == 1, "_U registered once"); }
    check(seen_version == 1, "version registered once");
    check(free_calls == 2, "free module name on success and failure");
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { test_row(module, i); }
    for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) { test_u_row(module, i); }
    char reference[4096];
    check(snprintf(reference, sizeof(reference), "%s/../data/uncertain_reference.tsv", argv[3]) < (int)sizeof(reference), "reference path");
    test_u_reference(module, reference);
    check_exports(header);
    check_docs(module);
    failures += replay(module, argv[2]);
    check(snprintf(reference, sizeof(reference), "%s/../data/plain_api.txt", argv[3]) < (int)sizeof(reference), "plain API path");
    test_gauss_pins(module, reference);
    test_gauss_edges(module);
    test_version(module);
    check_lifecycle(module);
    check(FreeLibrary(module) != 0, "unload XLL");
    (void)printf("XLL: %u registrations, valid bits and invalid inputs; %d failures\n", (unsigned)(sizeof(rows) / sizeof(rows[0])), failures);
    return failures == 0 ? 0 : 1;
}

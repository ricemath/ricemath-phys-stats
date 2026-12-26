#ifndef RICEMATH_XLL_TEST_REPLAY_H
#define RICEMATH_XLL_TEST_REPLAY_H
#include <errno.h>
#include <limits.h>
/* Replay of the results file through the UDFs. Included by harness.c; uses its rows table.
 * Line format: R, type, function number, label, argument bits, result bits, status, field. */
union entry {
    FARPROC any;
    XLOPER12 *(*f1)(double);
    XLOPER12 *(*f2)(double, double);
    XLOPER12 *(*f3)(double, double, double);
    XLOPER12 *(*f4)(double, double, double, double);
    XLOPER12 *(*f5)(double, double, double, double, double);
    XLOPER12 *(*f8)(double, double, double, double, double, double, double, double);
};
struct replay_stats { unsigned replayed, skipped, unregistered, differences; };
static XLOPER12 *invoke(FARPROC address, size_t count, const double *a) {
    union entry e = {.any = address};
    switch (count) {
    case 1: return e.f1(a[0]);
    case 2: return e.f2(a[0], a[1]);
    case 3: return e.f3(a[0], a[1], a[2]);
    case 4: return e.f4(a[0], a[1], a[2], a[3]);
    case 5: return e.f5(a[0], a[1], a[2], a[3], a[4]);
    case 8: return e.f8(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    default: return NULL;
    }
}
static int same_bits(double x, double y) {
    uint64_t left = 0; uint64_t right = 0;
    memcpy(&left, &x, sizeof(left)); memcpy(&right, &y, sizeof(right));
    return left == right;
}
/* Fills out with the numbers of a bits field (a "-" field is none, not hex); -1 if malformed. */
static int parse_bits(const char *text, double *out) {
    if (strcmp(text, "-") == 0) { return 0; }
    int count = 0;
    for (const char *p = text; count < 8; ++count) {
        char digits[17] = {0};
        if (strspn(p, "0123456789abcdef") != 16) { return -1; }
        memcpy(digits, p, 16);
        uint64_t bits = strtoull(digits, NULL, 16);
        memcpy(&out[count], &bits, sizeof(bits));
        p += 16;
        if (*p == '\0') { return count + 1; }
        if (*p != ',') { return -1; }
        ++p;
    }
    return -1;
}
static int result_matches(const XLOPER12 *result, int status, const double *expected, int count) {
    if (result == NULL) { return 0; }
    if (rm_physstats_error_kind(status) == RM_PHYSSTATS_ABSENT_LIMIT) {
        /* The limit that does not exist is #N/A in its cell; the other cells keep their numbers. */
        if (result->xltype != xltypeMulti || result->val.array.columns != count) { return 0; }
        for (int i = 0; i < count; ++i) {
            const XLOPER12 *cell = &result->val.array.lparray[i];
            int good = expected[i] != expected[i] ? cell->xltype == xltypeErr && cell->val.err == xlerrNA
                                                  : cell->xltype == xltypeNum && same_bits(cell->val.num, expected[i]);
            if (good == 0) { return 0; }
        }
        return 1;
    }
    if (status != 0) {
        int32_t kind = rm_physstats_error_kind(status);
        int32_t err = (kind == RM_PHYSSTATS_INVALID_INPUT || kind == RM_PHYSSTATS_NO_VALUE) ? xlerrNum : xlerrValue;
        return result->xltype == xltypeErr && result->val.err == err;
    }
    if (count == 1) { return result->xltype == xltypeNum && same_bits(result->val.num, expected[0]); }
    if (result->xltype != xltypeMulti || result->val.array.rows != 1 || result->val.array.columns != count) { return 0; }
    for (int i = 0; i < count; ++i) {
        const XLOPER12 *cell = &result->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !same_bits(cell->val.num, expected[i])) { return 0; }
    }
    return 1;
}
static void note(struct replay_stats *stats, const char *label, const char *what) {
    ++stats->differences;
    if (stats->differences <= 10) { (void)fprintf(stderr, "REPLAY DIFFERENCE %s: %s\n", label, what); }
}
/* Decimal fields must be nonnegative, complete and within the destination range. */
static int parse_decimal(const char *text, long maximum, long *out) {
    if (*text == '\0' || strspn(text, "0123456789") != strlen(text)) { return 0; }
    errno = 0;
    char *end = NULL;
    long value = strtol(text, &end, 10);
    if (errno == ERANGE || end == text || *end != '\0' || value < 0 || value > maximum) { return 0; }
    *out = value;
    return 1;
}
static void replay_line(HMODULE module, char *const *f, struct replay_stats *stats) {
    if (strcmp(f[1], "f64") != 0) { ++stats->skipped; return; }
    long id = 0;
    long parsed_status = 0;
    if (parse_decimal(f[2], LONG_MAX, &id) == 0 || parse_decimal(f[6], INT_MAX, &parsed_status) == 0) {
        note(stats, f[3], "invalid function number or status"); return;
    }
    if ((size_t)id >= sizeof(rows) / sizeof(rows[0])) { ++stats->unregistered; return; }
    FARPROC address = GetProcAddress(module, rows[id].proc);
    double args[8] = {0}; double expected[8] = {0};
    int arg_count = parse_bits(f[4], args);
    int count = parse_bits(f[5], expected);
    int status = (int)parsed_status;
    if (address == NULL || arg_count != (int)rows[id].nargs || count < 0 || (status == 0 && count == 0)) {
        note(stats, f[3], "unusable line or missing UDF"); return;
    }
    ++stats->replayed;
    if (result_matches(invoke(address, rows[id].nargs, args), status, expected, count) == 0) { note(stats, f[3], rows[id].proc); }
}
/* Returns the number of failures; a missing results file is one. */
static int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "FAIL: results file %s\n", path); return 1; }
    struct replay_stats stats = {0};
    char line[4096]; long declared = -1; unsigned lines = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        if (strncmp(line, "END ", 4) == 0) {
            if (parse_decimal(line + 4, LONG_MAX, &declared) == 0) { note(&stats, "END line", "invalid count"); }
            continue;
        }
        char *f[8] = {line};
        size_t found = 1;
        for (char *tab = strchr(line, '\t'); tab != NULL && found < 8; tab = strchr(tab, '\t')) { *tab = '\0'; f[found++] = ++tab; }
        if (found != 8 || strcmp(f[0], "R") != 0) { note(&stats, "line format", line); continue; }
        ++lines;
        replay_line(module, f, &stats);
    }
    (void)fclose(file);
    if (declared != (long)lines) { note(&stats, "END line", "count differs from the R lines"); }
    (void)printf("XLL replay: %u f64 lines replayed, %u f32 lines skipped, %u lines of unregistered functions, %u differences\n",
        stats.replayed, stats.skipped, stats.unregistered, stats.differences);
    return stats.differences == 0 && stats.replayed > 0 ? 0 : 1;
}
#endif

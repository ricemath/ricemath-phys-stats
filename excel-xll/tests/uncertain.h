#ifndef RICEMATH_XLL_TEST_UNCERTAIN_H
#define RICEMATH_XLL_TEST_UNCERTAIN_H
/* Included by harness.c: checks of the _U functions against the C calls and against
 * tests/data/uncertain_reference.tsv (value, and std_dev from the reference gradient). */
union uentry {
    FARPROC any;
    XLOPER12 *(*f2)(double, double);
    XLOPER12 *(*f4)(double, double, double, double);
    XLOPER12 *(*f6)(double, double, double, double, double, double);
    XLOPER12 *(*f8)(double, double, double, double, double, double, double, double);
    XLOPER12 *(*f10)(double, double, double, double, double, double, double, double, double, double);
};
/* a holds nt inputs, then nt standard deviations. */
static XLOPER12 *invoke_u(FARPROC address, size_t nt, const double *a) {
    union uentry e = {.any = address};
    switch (nt) {
    case 1: return e.f2(a[0], a[1]);
    case 2: return e.f4(a[0], a[1], a[2], a[3]);
    case 3: return e.f6(a[0], a[1], a[2], a[3], a[4], a[5]);
    case 4: return e.f8(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    case 5: return e.f10(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]);
    default: return NULL;
    }
}
static int is_error(const XLOPER12 *r, int32_t code) {
    return r != NULL && r->xltype == xltypeErr && r->val.err == code;
}
/* The result must be the array of the C call: value and std_dev bits, and the note text. */
static int u_matches(const XLOPER12 *r, const rm_measured_out *o, int outputs, int expect_note) {
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != outputs || r->val.array.columns != 3) { return 0; }
    for (int i = 0; i < outputs; ++i) {
        const XLOPER12 *c = &r->val.array.lparray[3 * (size_t)i];
        if (c[0].xltype != xltypeNum || c[1].xltype != xltypeNum || c[2].xltype != xltypeStr) { return 0; }
        if (!same_bits(c[0].val.num, o[i].value) || !same_bits(c[1].val.num, o[i].std_dev)) { return 0; }
        if (expect_note == 0 && c[2].val.str[0] != 0) { return 0; }
    }
    return 1;
}
static void test_u_row(HMODULE module, size_t row) {
    FARPROC address = symbol(module, urows[row].proc);
    const double *sample = NULL;
    for (size_t i = 0; i < sizeof(samples) / sizeof(samples[0]); ++i) {
        if (strcmp(samples[i].name, urows[row].c_name) == 0) { sample = samples[i].a; }
    }
    check(sample != NULL, "valid input for the _U UDF");
    if (address == NULL || sample == NULL) { return; }
    size_t nt = urows[row].nt;
    double in[10] = {0}; double exact[10] = {0}; double spread[10] = {0};
    rm_measured_out o[5]; rm_measured_out p[5];
    memset(o, 0, sizeof(o)); memset(p, 0, sizeof(p));
    for (size_t k = 0; k < nt; ++k) { in[k] = sample[k]; in[nt + k] = 0.0; exact[k] = sample[k]; }
    for (size_t k = 0; k < nt; ++k) { in[nt + k] = 0.0; }
    check(urows[row].reference(exact, exact + nt, o) == 0, "C uncertain call valid");
    check(u_matches(invoke_u(address, nt, in), o, urows[row].outputs, 0), "_U with exact inputs equals the C call");
    check(o[0].std_dev == 0.0, "all inputs exact gives std_dev 0");
    memcpy(spread, in, sizeof(spread));
    for (size_t k = urows[row].nc; k < nt; ++k) { spread[nt + k] = 0.01 * fabs(sample[k]); }
    int32_t code = urows[row].reference(sample, spread + nt, p);
    if ((code & 255) == RM_PHYS_STATS_UNAVAILABLE) {
        /* Every output lost at a seam: the whole call is an error, never a wrong std_dev. */
        check(is_error(invoke_u(address, nt, spread), xlerrNA), "all outputs unavailable gives #N/A");
    } else {
        if (code != 0) { (void)fprintf(stderr, "%s: C status %d\n", urows[row].c_name, (int)code); }
        check(code == 0, "C uncertain call with std_dev valid");
        check(u_matches(invoke_u(address, nt, spread), p, urows[row].outputs, 1), "_U with std_dev equals the C call");
    }
    if (urows[row].nc < nt) {
        double bad[10]; memcpy(bad, spread, sizeof(bad));
        bad[nt + urows[row].nc] = -1.0;
        check(is_error(invoke_u(address, nt, bad), xlerrNum), "negative std_dev gives #NUM!");
        bad[nt + urows[row].nc] = NAN;
        check(is_error(invoke_u(address, nt, bad), xlerrNum), "NaN std_dev gives #NUM!");
    }
    if (urows[row].nc > 0) {
        double bad[10]; memcpy(bad, in, sizeof(bad));
        bad[nt] = 1.0;
        check(is_error(invoke_u(address, nt, bad), xlerrNum), "std_dev of a count gives #NUM!");
    }
}
/* Splits a line at tabs, in place; returns the number of fields. */
static size_t split_fields(char *line, char **fields, size_t max, char sep) {
    size_t n = 0;
    fields[n++] = line;
    for (char *p = line; *p != '\0' && n < max; ++p) {
        if (*p == sep) { *p = '\0'; fields[n++] = p + 1; }
    }
    return n;
}
static size_t parse_list(char *text, char sep, double *out, size_t max) {
    char *parts[8];
    size_t n = split_fields(text, parts, max < 8 ? max : 8, sep);
    for (size_t i = 0; i < n; ++i) { out[i] = strtod(parts[i], NULL); }
    return n;
}
static int near_to(double a, double b) { return fabs(a - b) <= 1e-9 * fabs(b) + 1e-15; }
static size_t find_u_row(const char *name) {
    size_t count = sizeof(urows) / sizeof(urows[0]);
    size_t row = count;
    for (size_t i = 0; i < count; ++i) { if (strcmp(urows[i].c_name, name) == 0) { row = i; } }
    return row;
}
/* Which output row of the result the reference line describes. */
static size_t reference_output(const char *name, size_t nc, const double *head) {
    if (nc == 0) { return (size_t)head[0]; }
    if (strcmp(name, "cls_values") == 0 || strcmp(name, "discovery_p_value") == 0) { return (size_t)head[1]; }
    return 0;
}
static int reference_matches(const XLOPER12 *r, size_t out, const char *value, double variance) {
    if (r == NULL || r->xltype != xltypeMulti || out >= (size_t)r->val.array.rows) { return 0; }
    const XLOPER12 *c = &r->val.array.lparray[3 * out];
    return c[0].xltype == xltypeNum && c[1].xltype == xltypeNum &&
        near_to(c[0].val.num, strtod(value, NULL)) && near_to(c[1].val.num, sqrt(variance));
}
/* One line of the table; returns 1 when the line was replayed through the UDF. */
static int replay_u_line(HMODULE module, char **f) {
    size_t row = find_u_row(f[0]);
    if (row == sizeof(urows) / sizeof(urows[0])) { check(0, "reference function has a _U UDF"); return 0; }
    double head[3] = {0};
    double x[5] = {0};
    double g[5] = {0};
    size_t nh = parse_list(f[1], ':', head, 3);
    size_t nreal = parse_list(f[2], ';', x, 5);
    size_t ng = parse_list(f[4], ';', g, 5);
    size_t nc = urows[row].nc;
    size_t out = reference_output(f[0], nc, head);
    check(nh >= (nc == 0 ? 1U : nc) && nc + nreal == urows[row].nt && ng == nreal, "reference field counts");
    if (nc + nreal != urows[row].nt || ng != nreal) { return 0; }
    double in[10] = {0};
    double variance = 0.0;
    for (size_t k = 0; k < nc; ++k) { in[k] = head[k]; }
    for (size_t k = 0; k < nreal; ++k) {
        double sd = 0.05 * fabs(x[k]) + 0.01;
        in[nc + k] = x[k]; in[urows[row].nt + nc + k] = sd;
        variance += g[k] * sd * g[k] * sd;
    }
    FARPROC address = symbol(module, urows[row].proc);
    if (address == NULL) { return 0; }
    int ok = reference_matches(invoke_u(address, urows[row].nt, in), out, f[3], variance);
    if (!ok) { (void)fprintf(stderr, "reference mismatch: %s %s\n", f[0], f[1]); }
    check(ok, "_U agrees with the reference table");
    return 1;
}
static void test_u_reference(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    check(file != NULL, "uncertain_reference.tsv readable");
    if (file == NULL) { return; }
    char line[4096];
    unsigned checked = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '#' || line[0] == '\0') { continue; }
        char *f[6];
        if (split_fields(line, f, 6, '\t') < 5) { check(0, "reference line has 5 fields"); continue; }
        checked += (unsigned)replay_u_line(module, f);
    }
    (void)fclose(file);
    check(checked == 86, "86 reference rows replayed through the _U UDFs");
}
#endif

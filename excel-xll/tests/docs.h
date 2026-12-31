#ifndef RICEMATH_XLL_TEST_DOCS_H
#define RICEMATH_XLL_TEST_DOCS_H
/* Included by harness.c: document checks use its registered rows and exported calls. */
static const char docs_marker[] = "<!-- expected output of the XLL harness example -->";
#define DOC_EXAMPLES 4
#define DOC_LINE 512
static int example_lines(HMODULE module, char lines[DOC_EXAMPLES][DOC_LINE]) {
    static const struct {
        const char *proc; const char *formula; size_t nargs; double args[2]; int error;
    } examples[] = {
        {"xll_normal_sf", "=PHYSSTATS.NORMAL_SF(3)", 1, {3}, 0},
        {"xll_asimov_discovery_z", "=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100)", 2, {10, 100}, 0},
        {"xll_poisson_pmf", "=PHYSSTATS.POISSON_PMF(10,3.2)", 2, {10, 3.2}, 0},
        {"xll_asimov_discovery_z", "=PHYSSTATS.ASIMOV_DISCOVERY_Z(1,0)", 2, {1, 0}, 1},
    };
    for (size_t i = 0; i < DOC_EXAMPLES; ++i) {
        FARPROC address = symbol(module, examples[i].proc);
        if (address == NULL) { return 0; }
        const XLOPER12 *result = invoke(address, examples[i].nargs, examples[i].args);
        if (result == NULL) { return 0; }
        int length;
        if (examples[i].error != 0) {
            if (result->xltype != xltypeErr || result->val.err != xlerrNum) { return 0; }
            length = snprintf(lines[i], DOC_LINE, "%s = #NUM!", examples[i].formula);
        } else {
            if (result->xltype != xltypeNum) { return 0; }
            length = snprintf(lines[i], DOC_LINE, "%s = %.12g", examples[i].formula, result->val.num);
        }
        if (length < 0 || length >= DOC_LINE) { return 0; }
        (void)puts(lines[i]);
    }
    return 1;
}
/* Returns the first differing document line, or zero. Missing content differs at EOF. */
static unsigned compare_example(FILE *file, char expected[DOC_EXAMPLES][DOC_LINE], FILE *diagnostic) {
    char line[DOC_LINE]; unsigned number = 0; size_t matched = 0;
    int state = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        ++number;
        line[strcspn(line, "\r\n")] = '\0';
        if (state == 0) {
            state = strcmp(line, docs_marker) == 0;
            continue;
        }
        const char *wanted = matched < DOC_EXAMPLES ? expected[matched] : "```";
        if (state == 1) { wanted = "```text"; }
        if (strcmp(line, wanted) != 0) {
            if (diagnostic != NULL) {
                (void)fprintf(diagnostic, "docs/excel-xll.md:%u: expected [%s], found [%s]\n", number, wanted, line);
            }
            return number;
        }
        if (state == 1) { state = 2; }
        else if (matched == DOC_EXAMPLES) { return 0; }
        else { ++matched; }
    }
    if (diagnostic != NULL) {
        (void)fprintf(diagnostic, "docs/excel-xll.md:%u: missing example marker, fence or output line at EOF\n", number + 1);
    }
    return number + 1;
}
static void test_docs_comparison(void) {
    char expected[DOC_EXAMPLES][DOC_LINE] = {"one", "two", "three", "four"};
    static const struct { const char *body; unsigned difference; } cases[] = {
        {"```text\none\ntwo\nthree\nfour\n```\n", 0},
        {"```text\none\nchanged\nthree\nfour\n```\n", 4},
        {"```text\none\n", 4},
        {"```text\none\ntwo\nthree\nfour\nextra\n```\n", 7},
        {"```text\none\ntwo\nthree\nfour\n", 7},
        {"```sh\n", 2},
    };
    for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); ++i) {
        FILE *file = tmpfile();
        FILE *diagnostic = tmpfile();
        check(file != NULL && diagnostic != NULL, "document comparison temporary streams");
        if (file != NULL && diagnostic != NULL) {
            (void)fprintf(file, "%s\n%s", docs_marker, cases[i].body);
            check(fseek(file, 0, SEEK_SET) == 0, "document seek");
            check(compare_example(file, expected, diagnostic) == cases[i].difference, "first differing example line");
            if (cases[i].difference == 4 && i == 1) {
                char message[DOC_LINE]; check(fseek(diagnostic, 0, SEEK_SET) == 0, "diagnostic seek");
                check(fgets(message, sizeof(message), diagnostic) != NULL &&
                    strstr(message, ":4: expected [two], found [changed]") != NULL, "diagnostic names differing line and text");
            }
        }
        if (file != NULL) { (void)fclose(file); }
        if (diagnostic != NULL) { (void)fclose(diagnostic); }
    }
    FILE *empty = tmpfile();
    check(empty != NULL, "missing marker stream");
    if (empty != NULL) {
        check(compare_example(empty, expected, NULL) == 1, "missing marker rejected");
        (void)fclose(empty);
    }
}
static void check_docs(HMODULE module) {
    char expected[DOC_EXAMPLES][DOC_LINE] = {{0}};
    check(example_lines(module, expected), "example exported UDF results");
    FILE *file = fopen("docs/excel-xll.md", "r");
    check(file != NULL, "docs/excel-xll.md readable");
    if (file == NULL) { return; }
    unsigned listed_version = 0;
    unsigned listed[sizeof(rows) / sizeof(rows[0])] = {0};
    unsigned listed_u[sizeof(urows) / sizeof(urows[0])] = {0};
    char line[2048];
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "| `PHYSSTATS.VERSION` |", strlen("| `PHYSSTATS.VERSION` |")) == 0) { ++listed_version; }
        for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
            char cell[128];
            (void)snprintf(cell, sizeof(cell), "| `%s` |", rows[i].name);
            if (strncmp(line, cell, strlen(cell)) == 0) { ++listed[i]; }
        }
        for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) {
            char cell[128];
            (void)snprintf(cell, sizeof(cell), "| `%s` |", urows[i].name);
            if (strncmp(line, cell, strlen(cell)) == 0) { ++listed_u[i]; }
        }
    }
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (listed[i] != 1) { (void)fprintf(stderr, "Document must list %s exactly once in its function table\n", rows[i].name); }
        check(listed[i] == 1, "document registered Excel id");
    }
    for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) {
        if (listed_u[i] != 1) { (void)fprintf(stderr, "Document must list %s exactly once in its function table\n", urows[i].name); }
        check(listed_u[i] == 1, "document registered _U Excel id");
    }
    check(listed_version == 1, "document version Excel id");
    check(fseek(file, 0, SEEK_SET) == 0, "document seek");
    check(compare_example(file, expected, stderr) == 0, "document example matches exported UDFs");
    (void)fclose(file);
}
#endif

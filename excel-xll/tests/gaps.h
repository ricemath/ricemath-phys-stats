#ifndef RICEMATH_XLL_TEST_GAPS_H
#define RICEMATH_XLL_TEST_GAPS_H
/* Replay the generated plain API pins; input construction matches tests/plain_api_unchanged.rs. */
static void replay_gauss_pin(HMODULE module, const char *point_text, const char *name, int scaled) {
    char *tab = strchr(point_text, '\t');
    check(tab != NULL, "Gaussian pin has result field");
    if (tab == NULL) { return; }
    *tab++ = '\0';
    long point = 0;
    check(parse_decimal(point_text, 3, &point) && point > 0, "Gaussian pin point");
    if (point < 1 || point > 3) { return; }
    tab[strcspn(tab, "\r\n")] = '\0';
    double expected[8] = {0};
    check(parse_bits(tab, expected) == 2, "Gaussian pin has two endpoints");
    double x = (double)point;
    double cl = 0.8 + 0.04 * x;
    double args[3] = {x, cl, 0};
    size_t nargs = 2;
    if (scaled != 0) { args[1] = x + 1; args[2] = cl; nargs = 3; }
    char proc[128];
    (void)snprintf(proc, sizeof(proc), "xll_%s", name);
    FARPROC address = symbol(module, proc);
    if (address != NULL) {
        check(result_matches(invoke(address, nargs, args), 0, expected, 2), "Gaussian generated pin bits");
    }
}
static void test_gauss_pins(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    check(file != NULL, "plain API pins readable");
    if (file == NULL) { return; }
    const char *const names[] = {"fc_gauss_acceptance", "fc_gauss_interval", "fc_gauss_interval_sigma"};
    unsigned counts[3] = {0};
    char line[2048];
    while (fgets(line, sizeof(line), file) != NULL) {
        for (size_t i = 0; i < 3; ++i) {
            char prefix[128];
            (void)snprintf(prefix, sizeof(prefix), "bits::f64::%s::", names[i]);
            size_t length = strlen(prefix);
            if (strncmp(line, prefix, length) != 0) { continue; }
            replay_gauss_pin(module, line + length, names[i], i == 2);
            ++counts[i];
        }
    }
    (void)fclose(file);
    for (size_t i = 0; i < 3; ++i) { check(counts[i] == 3, "three generated pins per Gaussian function"); }
    (void)puts("XLL Gaussian replay: 9 generated pins");
}
static void test_gauss_edges(HMODULE module) {
    const char *const names[] = {"xll_fc_gauss_acceptance", "xll_fc_gauss_interval", "xll_fc_gauss_interval_sigma"};
    for (size_t i = 0; i < 3; ++i) {
        FARPROC address = symbol(module, names[i]);
        if (address == NULL) { continue; }
        size_t nargs = i == 2 ? 3U : 2U;
        size_t cl_index = nargs - 1;
        double args[3] = {0, 1, 0};
        const double expected[8] = {0};
        args[cl_index] = 0;
        check(result_matches(invoke(address, nargs, args), RM_PHYSSTATS_INVALID_INPUT, expected, 1), "Gaussian rejects zero confidence");
        args[cl_index] = 1;
        check(result_matches(invoke(address, nargs, args), RM_PHYSSTATS_INVALID_INPUT, expected, 1), "Gaussian rejects unit confidence");
    }
    FARPROC scaled = symbol(module, "xll_fc_gauss_interval_sigma");
    if (scaled != NULL) {
        const double args[3] = {-1, 0, 0.9};
        check(result_matches(invoke(scaled, 3, args), RM_PHYSSTATS_INVALID_INPUT, args, 1), "Gaussian rejects zero sigma");
    }
}
static void test_version(HMODULE module) {
    FARPROC address = symbol(module, "xll_version");
    XLOPER12 *(*version)(void) = NULL;
    memcpy((void *)&version, (const void *)&address, sizeof(version));
    if (version != NULL) {
        check(text_is(version(), rm_physstats_version()), "version text matches C library");
        check(text_is(version(), rm_physstats_version()), "version text on repeated call");
    }
}
#endif

/* C99 ABI smoke checks. Numeric rows below come from the generated fixtures.
 * Each case checks success, unchanged outputs on error, and optional details. */
#include "ricemath_physstats.h"
#include <math.h>
#include <float.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned int checks;
static int failed;

static void check(int passed, const char *name)
{
    ++checks;
    if (passed == 0) {
        (void)printf("FAIL: %s\n", name);
        failed = 1;
    }
}

static void detail_check(const RmPhysstatsErrorDetail *detail, int32_t code,
                         const char *field, const char *reason, const char *name)
{
    RmPhysstatsErrorDetail expected = {0};
    (void)snprintf(expected.field, sizeof expected.field, "%s", field);
    (void)snprintf(expected.reason, sizeof expected.reason, "%s", reason);
    check(detail->code == (code), name);
    check(detail->set == 0U, name);
    check(detail->expected == 0U && detail->found == 0U && detail->index == 0U, name);
    check(detail->expected_value == 0.0 && detail->found_value == 0.0, name);
    check(memcmp(detail->field, expected.field, sizeof expected.field) == 0, name);
    check(memcmp(detail->reason, expected.reason, sizeof expected.reason) == 0, name);
}

static int unchanged(const void *out, const unsigned char *saved, size_t size)
{
    return memcmp(out, saved, size) == 0;
}

#define UNPACK(...) __VA_ARGS__
#define SYMBOL_(name, suffix) rm_physstats_##name##suffix
#define SYMBOL(name, suffix) SYMBOL_(name, suffix)
#define PTR_real(out) (&(out)[0])
#define PTR_array(out) (&(out))

/* One case definition emits identical checks for float and double exports.
 * The expected values and bounds are copied mechanically from fixture rows. */
#define CASE(T, O, suffix, name, shape, n, args, bad, code, field, reason, position, values, bounds) \
static void test_##name##suffix(void) \
{ \
    struct { O before; O data[n]; O after; } storage; \
    unsigned char saved[sizeof storage]; \
    const double expected[n] = {UNPACK values}; \
    const double tolerance[n] = {UNPACK bounds}; \
    RmPhysstatsErrorDetail detail; \
    size_t i; \
    storage.before = 17; storage.after = 17; \
    for (i = 0; i < (n); ++i) { storage.data[i] = 17; } \
    (void)memset(&detail, 0x5a, sizeof detail); \
    check(SYMBOL(name, suffix)(UNPACK args, PTR_##shape(storage.data), &detail) == 0, #name #suffix " success"); \
    check(storage.before == 17 && storage.after == 17, #name #suffix " output width"); \
    detail_check(&detail, 0, "", "", #name #suffix " cleared detail"); \
    for (i = 0; i < (n); ++i) { \
        check(fabs((double)storage.data[i] - expected[i]) <= tolerance[i], #name #suffix " value"); \
    } \
    for (i = 0; i < (n); ++i) { storage.data[i] = 17; } \
    check(SYMBOL(name, suffix)(UNPACK args, PTR_##shape(storage.data), NULL) == RM_PHYSSTATS_OK, #name #suffix " null detail success"); \
    check(storage.before == 17 && storage.after == 17, #name #suffix " null detail output width"); \
    for (i = 0; i < (n); ++i) { \
        check(fabs((double)storage.data[i] - expected[i]) <= tolerance[i], #name #suffix " null detail value"); \
    } \
    for (i = 0; i < (n); ++i) { storage.data[i] = 17; } \
    (void)memset(&detail, 0x5a, sizeof detail); \
    (void)memcpy(saved, &storage, sizeof storage); \
    check(SYMBOL(name, suffix)(UNPACK bad, PTR_##shape(storage.data), &detail) == (code), #name #suffix " full error code"); \
    detail_check(&detail, code, field, reason, #name #suffix " error detail"); \
    check(unchanged(&storage, saved, sizeof storage), #name #suffix " error preserves output"); \
    check(SYMBOL(name, suffix)(UNPACK bad, PTR_##shape(storage.data), NULL) == (code), #name #suffix " null detail error"); \
    check(unchanged(&storage, saved, sizeof storage), #name #suffix " null detail preserves output"); \
    check(SYMBOL(name, suffix)(UNPACK bad, NULL, &detail) == 3 + 256 * (position), #name #suffix " null out code"); \
    detail_check(&detail, 3 + 256 * (position), "out", "the pointer is null", #name #suffix " null out detail"); \
    check(unchanged(&storage, saved, sizeof storage), #name #suffix " null out no write"); \
    check(SYMBOL(name, suffix)(UNPACK args, NULL, &detail) == RM_PHYSSTATS_NULL_POINTER + 256 * (position), #name #suffix " valid inputs null out"); \
    detail_check(&detail, RM_PHYSSTATS_NULL_POINTER + 256 * (position), "out", "the pointer is null", #name #suffix " valid null detail"); \
    check(unchanged(&storage, saved, sizeof storage), #name #suffix " valid null out no write"); \
    check(SYMBOL(name, suffix)(UNPACK args, NULL, NULL) == 3 + 256 * (position), #name #suffix " both null"); \
}

/* cases.tsv: asimov_discovery_z, 0.0_1.0 */ CASE(double, double, , asimov_discovery_z, real, 1,
     ((double)0.0, (double)1.0), ((double)-1.0, (double)1.0), 257, "s", "must be at least 0", 3,
     (0.0), (0.0))
/* cases_f32.tsv: asimov_discovery_z, 0.0_1.0 */ CASE(float, float, _f32, asimov_discovery_z, real, 1,
     ((float)0.0, (float)1.0), ((float)-1.0, (float)1.0), 257, "s", "must be at least 0", 3,
     (0.0), (0.0))
/* cases.tsv: asimov_discovery_z_unc, 5.0_10.0_0.0 */ CASE(double, double, , asimov_discovery_z_unc, real, 1,
     ((double)5.0, (double)10.0, (double)0.0), ((double)1.0, (double)1.0, (double)-1.0), 769, "sigma_b", "must be at least 0", 4,
     (1.4710381515259663), (5.2261773629637044e-15))
/* cases_f32.tsv: asimov_discovery_z_unc, 1.0_1.0_1e-200 */ CASE(float, float, _f32, asimov_discovery_z_unc, real, 1,
     ((float)1.0, (float)1.0, (float)0.0), ((float)1.0, (float)1.0, (float)-1.0), 769, "sigma_b", "must be at least 0", 4,
     (0.8789702624320013), (1.676502728332522e-06))
/* cases.tsv: asimov_exclusion_z, 0.0_1.0 */ CASE(double, double, , asimov_exclusion_z, real, 1,
     ((double)0.0, (double)1.0), ((double)1.0, (double)0.0), 513, "b", "must be above 0", 3,
     (0.0), (0.0))
/* cases_f32.tsv: asimov_exclusion_z, 0.0_1.0 */ CASE(float, float, _f32, asimov_exclusion_z, real, 1,
     ((float)0.0, (float)1.0), ((float)1.0, (float)0.0), 513, "b", "must be above 0", 3,
     (0.0), (0.0))
/* cases.tsv: normal_sf, 0.0 */ CASE(double, double, , normal_sf, real, 1,
     ((double)0.0), ((double)NAN), 257, "z", "must not be NaN", 2,
     (0.5), (0.0))
/* cases_f32.tsv: normal_sf, 0.0 */ CASE(float, float, _f32, normal_sf, real, 1,
     ((float)0.0), ((float)NAN), 257, "z", "must not be NaN", 2,
     (0.5), (0.0))
/* cases.tsv: normal_cdf, 0.0 */ CASE(double, double, , normal_cdf, real, 1,
     ((double)0.0), ((double)NAN), 257, "z", "must not be NaN", 2,
     (0.5), (0.0))
/* cases_f32.tsv: normal_cdf, 0.0 */ CASE(float, float, _f32, normal_cdf, real, 1,
     ((float)0.0), ((float)NAN), 257, "z", "must not be NaN", 2,
     (0.5), (0.0))
/* cases.tsv: z_from_p, 0.5 */ CASE(double, double, , z_from_p, real, 1,
     ((double)0.5), ((double)0.0), 257, "p", "must be above 0", 2,
     (0.0), (0.0))
/* cases_f32.tsv: z_from_p, 0.5 */ CASE(float, float, _f32, z_from_p, real, 1,
     ((float)0.5), ((float)0.0), 257, "p", "must be above 0", 2,
     (0.0), (0.0))
/* cases.tsv: p_value_from_q, 0.0 */ CASE(double, double, , p_value_from_q, array, 2,
     ((double)0.0), ((double)-1.0), 257, "q", "must be at least 0", 2,
     (0.5, 0.0), (0.0, 0.0))
/* cases_f32.tsv: p_value_from_q, 0.0 */ CASE(float, float, _f32, p_value_from_q, array, 2,
     ((float)0.0), ((float)-1.0), 257, "q", "must be at least 0", 2,
     (0.5, 0.0), (0.0, 0.0))
/* cases.tsv: p_value_q_tilde, 0.0_1.0 */ CASE(double, double, , p_value_q_tilde, array, 2,
     ((double)0.0, (double)1.0), ((double)1.0, (double)0.0), 513, "mu_over_sigma", "must be above 0", 3,
     (0.5, 0.0), (0.0, 0.0))
/* cases_f32.tsv: p_value_q_tilde, 0.0_1.0 */ CASE(float, float, _f32, p_value_q_tilde, array, 2,
     ((float)0.0, (float)1.0), ((float)1.0, (float)0.0), 513, "mu_over_sigma", "must be above 0", 3,
     (0.5, 0.0), (0.0, 0.0))
/* cases.tsv: cls_from_q, 0.0_0.0 */ CASE(double, double, , cls_from_q, real, 1,
     ((double)0.0, (double)0.0), ((double)1.0, (double)-1.0), 513, "q_asimov", "must be at least 0", 3,
     (1.0), (0.0))
/* cases_f32.tsv: cls_from_q, 0.0_0.0 */ CASE(float, float, _f32, cls_from_q, real, 1,
     ((float)0.0, (float)0.0), ((float)1.0, (float)-1.0), 513, "q_asimov", "must be at least 0", 3,
     (1.0), (0.0))
/* cases.tsv: expected_cls_limit, 0.3_0.9_0.0 */ CASE(double, double, , expected_cls_limit, real, 1,
     ((double)0.3, (double)0.9, (double)0.0), ((double)0.0, (double)0.95, (double)0.0), 257, "sigma", "must be above 0", 4,
     (0.49345608808544184), (1.753108194028534e-15))
/* cases_f32.tsv: expected_cls_limit, 1.0_0.95_0.0 */ CASE(float, float, _f32, expected_cls_limit, real, 1,
     ((float)1.0, (float)0.949999988079071, (float)0.0), ((float)0.0, (float)0.95, (float)0.0), 257, "sigma", "must be above 0", 4,
     (1.959963882556022), (3.7383344317551078e-06))
/* cases.tsv: gross_vitells_p_global, 0.0_0.0_0.0 */ CASE(double, double, , gross_vitells_p_global, real, 1,
     ((double)0.0, (double)0.0, (double)0.0), ((double)1.0, (double)-1.0, (double)1.0), 513, "n_ref", "must be at least 0", 4,
     (0.5), (0.0))
/* cases_f32.tsv: gross_vitells_p_global, 0.0_0.0_0.0 */ CASE(float, float, _f32, gross_vitells_p_global, real, 1,
     ((float)0.0, (float)0.0, (float)0.0), ((float)1.0, (float)-1.0, (float)1.0), 513, "n_ref", "must be at least 0", 4,
     (0.5), (0.0))
/* cases.tsv: trials_factor, 9.0_0.0_0.0 */ CASE(double, double, , trials_factor, real, 1,
     ((double)9.0, (double)0.0, (double)0.0), ((double)1.0, (double)1.0, (double)-1.0), 769, "q_ref", "must be at least 0", 4,
     (1.0), (0.0))
/* cases_f32.tsv: trials_factor, 9.0_0.0_0.0 */ CASE(float, float, _f32, trials_factor, real, 1,
     ((float)9.0, (float)0.0, (float)0.0), ((float)1.0, (float)1.0, (float)-1.0), 769, "q_ref", "must be at least 0", 4,
     (1.0), (0.0))
/* cases.tsv: sidak_p_global, 1.0_5.0 */ CASE(double, double, , sidak_p_global, real, 1,
     ((double)1.0, (double)5.0), ((double)-1.0, (double)1.0), 257, "p_local", "must be finite and in [0, 1]", 3,
     (1.0), (0.0))
/* cases_f32.tsv: sidak_p_global, 1.0_5.0 */ CASE(float, float, _f32, sidak_p_global, real, 1,
     ((float)1.0, (float)5.0), ((float)-1.0, (float)1.0), 257, "p_local", "must be finite and in [0, 1]", 3,
     (1.0), (0.0))
/* cases.tsv: li_ma_z, 0_0_0.2 */ CASE(double, double, , li_ma_z, real, 1,
     (0, 0, (double)0.2), (1000001, 1, (double)1.0), 257, "n_on", "must be at most 1e6", 4,
     (0.0), (0.0))
/* cases_f32.tsv: li_ma_z, 10_20_0.5 */ CASE(float, float, _f32, li_ma_z, real, 1,
     (10, 20, (float)0.5), (1000001, 1, (float)1.0), 257, "n_on", "must be at most 1e6", 4,
     (0.0), (0.0))
/* cases.tsv: onoff_profile_b, 0_0_1.0_0.0 */ CASE(double, double, , onoff_profile_b, real, 1,
     (0, 0, (double)1.0, (double)0.0), (1, 1000001, (double)1.0, (double)1.0), 513, "n_off", "must be at most 1e6", 5,
     (0.0), (0.0))
/* cases_f32.tsv: onoff_profile_b, 0_0_1.0_0.0 */ CASE(float, float, _f32, onoff_profile_b, real, 1,
     (0, 0, (float)1.0, (float)0.0), (1, 1000001, (float)1.0, (float)1.0), 513, "n_off", "must be at most 1e6", 5,
     (0.0), (0.0))
/* cases.tsv: onoff_q, 10_20_2.0_0.0 */ CASE(double, double, , onoff_q, real, 1,
     (10, 20, (double)2.0, (double)0.0), (1, 1, (double)0.0, (double)1.0), 769, "tau", "must be above 0", 5,
     (0.0), (0.0))
/* cases_f32.tsv: onoff_q, 10_20_2.0_0.0 */ CASE(float, float, _f32, onoff_q, real, 1,
     (10, 20, (float)2.0, (float)0.0), (1, 1, (float)0.0, (float)1.0), 769, "tau", "must be above 0", 5,
     (0.0), (0.0))
/* cases.tsv: poisson_pmf, 0_0.0 */ CASE(double, double, , poisson_pmf, real, 1,
     (0, (double)0.0), (1, (double)-1.0), 513, "mu", "must be at least 0", 3,
     (1.0), (0.0))
/* cases_f32.tsv: poisson_pmf, 0_0.0 */ CASE(float, float, _f32, poisson_pmf, real, 1,
     (0, (float)0.0), (1, (float)-1.0), 513, "mu", "must be at least 0", 3,
     (1.0), (0.0))
/* cases.tsv: poisson_cdf, 0_0.0 */ CASE(double, double, , poisson_cdf, real, 1,
     (0, (double)0.0), (1, (double)-1.0), 513, "mu", "must be at least 0", 3,
     (1.0), (0.0))
/* cases_f32.tsv: poisson_cdf, 0_0.0 */ CASE(float, float, _f32, poisson_cdf, real, 1,
     (0, (float)0.0), (1, (float)-1.0), 513, "mu", "must be at least 0", 3,
     (1.0), (0.0))
/* cases.tsv: poisson_sf, 0_5.0 */ CASE(double, double, , poisson_sf, real, 1,
     (0, (double)5.0), (1, (double)-1.0), 513, "mu", "must be at least 0", 3,
     (1.0), (0.0))
/* cases_f32.tsv: poisson_sf, 0_5.0 */ CASE(float, float, _f32, poisson_sf, real, 1,
     (0, (float)5.0), (1, (float)-1.0), 513, "mu", "must be at least 0", 3,
     (1.0), (0.0))
/* cases.tsv: cls_values, 0_1.0_0.0 */ CASE(double, double, , cls_values, array, 3,
     (0, (double)1.0, (double)0.0), (1, (double)-1.0, (double)1.0), 513, "s", "must be at least 0", 4,
     (0.36787944117144233, 1.0, 0.36787944117144233), (1.3069703227992674e-15, 0.0, 1.3069703227992674e-15))
/* cases_f32.tsv: cls_values, 0_1.0_0.0 */ CASE(float, float, _f32, cls_values, array, 3,
     (0, (float)1.0, (float)0.0), (1, (float)-1.0, (float)1.0), 513, "s", "must be at least 0", 4,
     (0.36787944117144233, 1.0, 0.36787944117144233), (7.016743491581771e-07, 0.0, 7.016743491581771e-07))
/* cases.tsv: cls_upper_limit, 1_0.5_0.9 */ CASE(double, double, , cls_upper_limit, real, 1,
     (1, (double)0.5, (double)0.9), (1, (double)1.0, (double)2.0), 769, "cl", "must be above 0 and below 1", 4,
     (3.508195694247619), (1.2463614830862536e-14))
/* cases_f32.tsv: cls_upper_limit, 0_0.0_0.95 */ CASE(float, float, _f32, cls_upper_limit, real, 1,
     (0, (float)0.0, (float)0.949999988079071), (1, (float)1.0, (float)2.0), 769, "cl", "must be above 0 and below 1", 4,
     (2.99573203513544), (5.71390540148819e-06))
/* cases.tsv: cls_expected_limits, 5.5_0.9 */ CASE(double, double, , cls_expected_limits, array, 5,
     ((double)5.5, (double)0.9), ((double)1.0, (double)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (2.6438662111515407, 3.5721757363684534, 4.916113385856145, 7.73623367860912, 11.125154549548794), (9.392899653276532e-15, 1.2690917601675457e-14, 1.7465543272465373e-14, 2.748462321239174e-14, 3.9524488746951627e-14))
/* cases_f32.tsv: cls_expected_limits, 0.5_0.95 */ CASE(float, float, _f32, cls_expected_limits, array, 5,
     ((float)0.5, (float)0.949999988079071), ((float)1.0, (float)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (2.99573203513544, 2.99573203513544, 2.99573203513544, 4.358090649852628, 5.815610965697561), (5.71390540148819e-06, 5.71390540148819e-06, 5.71390540148819e-06, 8.31239824266935e-06, 1.1092397624392627e-05))
/* cases.tsv: discovery_p_value, 1_0.5 */ CASE(double, double, , discovery_p_value, array, 2,
     (1, (double)0.5), (1, (double)0.0), 513, "b", "must be above 0", 3,
     (0.3934693402873666, 0.27028802073873587), (1.3978839074275363e-15, 9.602559484944204e-16))
/* cases_f32.tsv: discovery_p_value, 1_0.5 */ CASE(float, float, _f32, discovery_p_value, array, 2,
     (1, (float)0.5), (1, (float)0.0), 513, "b", "must be above 0", 3,
     (0.3934693402873666, 0.27028802073873587), (7.50483208250745e-07, 1.031066973643249e-06))
/* cases.tsv: lr_discovery_z, 3_3.0 */ CASE(double, double, , lr_discovery_z, real, 1,
     (3, (double)3.0), (1, (double)0.0), 513, "b", "must be above 0", 3,
     (0.0), (0.0))
/* cases_f32.tsv: lr_discovery_z, 3_3.0 */ CASE(float, float, _f32, lr_discovery_z, real, 1,
     (3, (float)3.0), (1, (float)0.0), 513, "b", "must be above 0", 3,
     (0.0), (0.0))
/* cases.tsv: discovery_count, 1e-30_1.0 */ CASE(double, uint32_t, , discovery_count, real, 1,
     ((double)1e-30, (double)1.0), ((double)0.0, (double)1.0), 257, "b", "must be above 0", 3,
     (1.0), (0.0))
/* cases_f32.tsv: discovery_count, 1e-30_1.0 */ CASE(float, uint32_t, _f32, discovery_count, real, 1,
     ((float)1.0000000031710769e-30, (float)1.0), ((float)0.0, (float)1.0), 257, "b", "must be above 0", 3,
     (1.0), (0.0))
/* cases.tsv: fc_acceptance, 0.0_0.0_0.9 */ CASE(double, uint32_t, , fc_acceptance, array, 2,
     ((double)0.0, (double)0.0, (double)0.9), ((double)-1.0, (double)1.0, (double)0.9), 257, "mu", "must be at least 0", 4,
     (0.0, 0.0), (0.0, 0.0))
/* cases_f32.tsv: fc_acceptance, 0.0_0.0_0.9 */ CASE(float, uint32_t, _f32, fc_acceptance, array, 2,
     ((float)0.0, (float)0.0, (float)0.8999999761581421), ((float)-1.0, (float)1.0, (float)0.9), 257, "mu", "must be at least 0", 4,
     (0.0, 0.0), (0.0, 0.0))
/* cases.tsv: fc_interval, 0_0.0_0.9_0.01_10.005 */ CASE(double, double, , fc_interval, array, 2,
     (0, (double)0.0, (double)0.9, (double)0.01, (double)10.005), (1, (double)-1.0, (double)0.9, (double)0.1, (double)5.0), 513, "b", "must be at least 0", 6,
     (0.0, 2.43), (0.0, 8.633094239485218e-15))
/* cases_f32.tsv: fc_interval, 0_0.0_0.9_0.01_10.005 */ CASE(float, float, _f32, fc_interval, array, 2,
     (0, (float)0.0, (float)0.8999999761581421, (float)0.009999999776482582, (float)10.005000114440918), (1, (float)-1.0, (float)0.9, (float)0.1, (float)5.0), 513, "b", "must be at least 0", 6,
     (0.0, 2.4299999456852674), (0.0, 4.634857074137244e-06))
/* cases.tsv: upper_limit, 0_0.9 */ CASE(double, double, , upper_limit, real, 1,
     (0, (double)0.9), (1, (double)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (2.302585092994046), (8.18042555648207e-15))
/* cases_f32.tsv: upper_limit, 0_0.95 */ CASE(float, float, _f32, upper_limit, real, 1,
     (0, (float)0.949999988079071), (1, (float)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (2.99573203513544), (5.71390540148819e-06))
/* cases.tsv: lower_limit, 0_0.9 */ CASE(double, double, , lower_limit, real, 1,
     (0, (double)0.9), (1, (double)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (0.0), (0.0))
/* cases_f32.tsv: lower_limit, 0_0.9 */ CASE(float, float, _f32, lower_limit, real, 1,
     (0, (float)0.8999999761581421), (1, (float)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (0.0), (0.0))
/* cases.tsv: central_interval, 0_0.9 */ CASE(double, double, , central_interval, array, 2,
     (0, (double)0.9), (1, (double)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (0.0, 2.9957322735539913), (0.0, 1.0642979026279389e-14))
/* cases_f32.tsv: central_interval, 0_0.9 */ CASE(float, float, _f32, central_interval, array, 2,
     (0, (float)0.8999999761581421), (1, (float)2.0), 513, "cl", "must be above 0 and below 1", 3,
     (0.0, 2.99573203513544), (0.0, 5.71390540148819e-06))

/* Given a second numerical argument of NaN, when called, then INVALID_INPUT
 * identifies zero-based argument 1 through the documented return-code encoding.
 * The core carries no numeric index, so detail.index and its set bit stay zero. */
#define NAN_SECOND(T, O, suffix, name, shape, n, first, field, reason) \
static void nan_second_##name##suffix(void) \
{ \
    O out[n]; \
    unsigned char saved[sizeof out]; \
    RmPhysstatsErrorDetail detail; \
    int32_t code; \
    size_t i; \
    for (i = 0; i < (n); ++i) { out[i] = 17; } \
    (void)memcpy(saved, out, sizeof out); \
    (void)memset(&detail, 0x5a, sizeof detail); \
    code = SYMBOL(name, suffix)(first, (T)NAN, PTR_##shape(out), &detail); \
    check(code == RM_PHYSSTATS_INVALID_INPUT + 256 * 2, #name #suffix " second NaN code"); \
    check(rm_physstats_error_kind(code) == RM_PHYSSTATS_INVALID_INPUT, #name #suffix " second NaN kind"); \
    check(detail.code / 256 - 1 == 1, #name #suffix " second argument index"); \
    detail_check(&detail, code, field, reason, #name #suffix " second NaN detail"); \
    check(unchanged(out, saved, sizeof out), #name #suffix " second NaN preserves output"); \
    check(SYMBOL(name, suffix)(first, (T)NAN, PTR_##shape(out), NULL) == code, #name #suffix " second NaN optional detail"); \
    check(unchanged(out, saved, sizeof out), #name #suffix " second NaN optional preserves output"); \
}

#define NAN_BOTH(O, name, shape, n, first, field, reason) \
    NAN_SECOND(double, O, , name, shape, n, first, field, reason) \
    NAN_SECOND(float, O, _f32, name, shape, n, first, field, reason)

/* All two-input numerical exports, including count/real inputs and count output. */
#define NAN_REAL_BOTH(name, shape, n, first, field, reason) \
    NAN_SECOND(double, double, , name, shape, n, first, field, reason) \
    NAN_SECOND(float, float, _f32, name, shape, n, first, field, reason)

NAN_REAL_BOTH(asimov_discovery_z, real, 1, 1, "b", "must be finite")
NAN_REAL_BOTH(asimov_exclusion_z, real, 1, 1, "b", "must be finite")
NAN_REAL_BOTH(p_value_q_tilde, array, 2, 1, "mu_over_sigma", "must be finite")
NAN_REAL_BOTH(cls_from_q, real, 1, 1, "q_asimov", "must be finite")
NAN_REAL_BOTH(sidak_p_global, real, 1, 1, "trials", "must be finite and at least 1")
NAN_REAL_BOTH(poisson_pmf, real, 1, 1, "mu", "must be finite")
NAN_REAL_BOTH(poisson_cdf, real, 1, 1, "mu", "must be finite")
NAN_REAL_BOTH(poisson_sf, real, 1, 1, "mu", "must be finite")
NAN_REAL_BOTH(cls_expected_limits, array, 5, 1, "cl", "must be finite")
NAN_REAL_BOTH(discovery_p_value, array, 2, 1, "b", "must be finite")
NAN_REAL_BOTH(lr_discovery_z, real, 1, 1, "b", "must be finite")
NAN_BOTH(uint32_t, discovery_count, real, 1, 1, "z", "must be finite")
NAN_REAL_BOTH(upper_limit, real, 1, 1, "cl", "must be finite")
NAN_REAL_BOTH(lower_limit, real, 1, 1, "cl", "must be finite")
NAN_REAL_BOTH(central_interval, array, 2, 1, "cl", "must be finite")

/* Given finite f32 inputs whose ratio overflows, when each Asimov export is
 * called, then NO_VALUE leaves the output unchanged and clears numeric flags. */
#define SMOKE_OVERFLOW(name, args) \
static void overflow_##name(void) \
{ \
    float out = 17; \
    unsigned char saved[sizeof out]; \
    RmPhysstatsErrorDetail detail; \
    (void)memcpy(saved, &out, sizeof out); \
    (void)memset(&detail, 0x5a, sizeof detail); \
    check(SYMBOL(name, _f32)(UNPACK args, &out, &detail) == RM_PHYSSTATS_NO_VALUE, #name " overflow status"); \
    detail_check(&detail, RM_PHYSSTATS_NO_VALUE, "", "s / b is not finite", #name " overflow detail"); \
    check(unchanged(&out, saved, sizeof out), #name " overflow preserves output"); \
    check(SYMBOL(name, _f32)(UNPACK args, &out, NULL) == RM_PHYSSTATS_NO_VALUE, #name " overflow optional detail"); \
    check(unchanged(&out, saved, sizeof out), #name " overflow optional preserves output"); \
}

SMOKE_OVERFLOW(asimov_discovery_z, (FLT_MAX, FLT_MIN))
SMOKE_OVERFLOW(asimov_exclusion_z, (FLT_MAX, FLT_MIN))
SMOKE_OVERFLOW(asimov_discovery_z_unc, (FLT_MAX, FLT_MIN, 0.0F))

static void error_variants(void)
{
    nan_second_asimov_discovery_z();
    nan_second_asimov_discovery_z_f32();
    nan_second_asimov_exclusion_z();
    nan_second_asimov_exclusion_z_f32();
    nan_second_p_value_q_tilde();
    nan_second_p_value_q_tilde_f32();
    nan_second_cls_from_q();
    nan_second_cls_from_q_f32();
    nan_second_sidak_p_global();
    nan_second_sidak_p_global_f32();
    nan_second_poisson_pmf();
    nan_second_poisson_pmf_f32();
    nan_second_poisson_cdf();
    nan_second_poisson_cdf_f32();
    nan_second_poisson_sf();
    nan_second_poisson_sf_f32();
    nan_second_cls_expected_limits();
    nan_second_cls_expected_limits_f32();
    nan_second_discovery_p_value();
    nan_second_discovery_p_value_f32();
    nan_second_lr_discovery_z();
    nan_second_lr_discovery_z_f32();
    nan_second_discovery_count();
    nan_second_discovery_count_f32();
    nan_second_upper_limit();
    nan_second_upper_limit_f32();
    nan_second_lower_limit();
    nan_second_lower_limit_f32();
    nan_second_central_interval();
    nan_second_central_interval_f32();
    overflow_asimov_discovery_z();
    overflow_asimov_exclusion_z();
    overflow_asimov_discovery_z_unc();
}

static void layout(void)
{
    check(sizeof(RmPhysstatsErrorDetail) == 208U, "detail sizeof");
    check(offsetof(RmPhysstatsErrorDetail, code) == 0U, "detail offsetof code");
    check(offsetof(RmPhysstatsErrorDetail, set) == 4U, "detail offsetof set");
    check(offsetof(RmPhysstatsErrorDetail, expected) == 8U, "detail offsetof expected");
    check(offsetof(RmPhysstatsErrorDetail, found) == 16U, "detail offsetof found");
    check(offsetof(RmPhysstatsErrorDetail, index) == 24U, "detail offsetof index");
    check(offsetof(RmPhysstatsErrorDetail, expected_value) == 32U, "detail offsetof expected_value");
    check(offsetof(RmPhysstatsErrorDetail, found_value) == 40U, "detail offsetof found_value");
    check(offsetof(RmPhysstatsErrorDetail, field) == 48U, "detail offsetof field");
    check(offsetof(RmPhysstatsErrorDetail, reason) == 80U, "detail offsetof reason");
}

static void fixed_functions(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error", "absent_limit", "unknown"
    };
    int32_t kind;
    for (kind = 0; kind < 8; ++kind) {
        check(rm_physstats_error_kind(768 + kind) == kind, "error kind low byte");
        check(strcmp(rm_physstats_error_kind_name(768 + kind), names[kind]) == 0, "error kind name");
    }
    check(strcmp(rm_physstats_version(), "0.1.2") == 0, "version");
}

int main(void)
{
    layout();
    fixed_functions();
    error_variants();
    test_asimov_discovery_z();
    test_asimov_discovery_z_f32();
    test_asimov_discovery_z_unc();
    test_asimov_discovery_z_unc_f32();
    test_asimov_exclusion_z();
    test_asimov_exclusion_z_f32();
    test_normal_sf();
    test_normal_sf_f32();
    test_normal_cdf();
    test_normal_cdf_f32();
    test_z_from_p();
    test_z_from_p_f32();
    test_p_value_from_q();
    test_p_value_from_q_f32();
    test_p_value_q_tilde();
    test_p_value_q_tilde_f32();
    test_cls_from_q();
    test_cls_from_q_f32();
    test_expected_cls_limit();
    test_expected_cls_limit_f32();
    test_gross_vitells_p_global();
    test_gross_vitells_p_global_f32();
    test_trials_factor();
    test_trials_factor_f32();
    test_sidak_p_global();
    test_sidak_p_global_f32();
    test_li_ma_z();
    test_li_ma_z_f32();
    test_onoff_profile_b();
    test_onoff_profile_b_f32();
    test_onoff_q();
    test_onoff_q_f32();
    test_poisson_pmf();
    test_poisson_pmf_f32();
    test_poisson_cdf();
    test_poisson_cdf_f32();
    test_poisson_sf();
    test_poisson_sf_f32();
    test_cls_values();
    test_cls_values_f32();
    test_cls_upper_limit();
    test_cls_upper_limit_f32();
    test_cls_expected_limits();
    test_cls_expected_limits_f32();
    test_discovery_p_value();
    test_discovery_p_value_f32();
    test_lr_discovery_z();
    test_lr_discovery_z_f32();
    test_discovery_count();
    test_discovery_count_f32();
    test_fc_acceptance();
    test_fc_acceptance_f32();
    test_fc_interval();
    test_fc_interval_f32();
    test_upper_limit();
    test_upper_limit_f32();
    test_lower_limit();
    test_lower_limit_f32();
    test_central_interval();
    test_central_interval_f32();
    (void)printf("%u checks\n", checks);
    return failed;
}

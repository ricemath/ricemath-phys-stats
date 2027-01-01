/* Shared shape macros (included once), then one row per UDF:
 * UDF(C suffix, Excel id, arguments, result, help including units).
 * Row order equals the function numbers of the fixture results file.
 * Arguments: R real, C count (a whole number from 0 to 4294967295), in call order.
 * Result: S number, A2/A3/A5 one-row array, U count, U2 two counts. */
#ifndef RICEMATH_UDF_SHAPES
#define RICEMATH_UDF_SHAPES
#define CAT(a, b) CAT_I(a, b)
#define CAT_I(a, b) a##b
#define N_R1 1
#define N_R2 2
#define N_R3 3
#define N_CR 2
#define N_RR 2
#define N_CCR 3
#define N_CRR 3
#define N_CCRR 4
#define N_CRRRR 5
#define N_CCRRR 5
#define N_CCRRRCRR 8
#define M_R1 0U
#define M_R2 0U
#define M_R3 0U
#define M_RR 0U
#define M_CR 1U
#define M_CCR 3U
#define M_CRR 1U
#define M_CCRR 3U
#define M_CRRRR 1U
#define M_CCRRR 3U
#define M_CCRRRCRR 35U
#define CALL_R1 d[0]
#define CALL_R2 d[0], d[1]
#define CALL_RR d[0], d[1]
#define CALL_R3 d[0], d[1], d[2]
#define CALL_CR u[0], d[1]
#define CALL_CCR u[0], u[1], d[2]
#define CALL_CRR u[0], d[1], d[2]
#define CALL_CCRR u[0], u[1], d[2], d[3]
#define CALL_CRRRR u[0], d[1], d[2], d[3], d[4]
#define CALL_CCRRR u[0], u[1], d[2], d[3], d[4]
#define CALL_CCRRRCRR u[0], u[1], d[2], d[3], d[4], u[5], d[6], d[7]
#define OUTN_S 1
#define OUTN_U 1
#define OUTN_A2 2
#define OUTN_U2 2
#define OUTN_A3 3
#define OUTN_A5 5
#define OUT_SHAPE(type, count, ptr, fn, ...) \
    type v[count] = {0}; \
    int32_t code = rm_physstats_##fn(__VA_ARGS__, ptr, NULL); \
    for (size_t k = 0; (code == RM_PHYSSTATS_OK || code == RM_PHYSSTATS_ABSENT_LIMIT) && k < (count); ++k) { res[k] = (double)v[k]; } \
    return code;
#define OUT_S(fn, ...) OUT_SHAPE(double, 1, v, fn, __VA_ARGS__)
#define OUT_U(fn, ...) OUT_SHAPE(uint32_t, 1, v, fn, __VA_ARGS__)
#define OUT_A2(fn, ...) OUT_SHAPE(double, 2, &v, fn, __VA_ARGS__)
#define OUT_U2(fn, ...) OUT_SHAPE(uint32_t, 2, &v, fn, __VA_ARGS__)
#define OUT_A3(fn, ...) OUT_SHAPE(double, 3, &v, fn, __VA_ARGS__)
#define OUT_A5(fn, ...) OUT_SHAPE(double, 5, &v, fn, __VA_ARGS__)
#define TYPE_1 "QB$"
#define TYPE_2 "QBB$"
#define TYPE_3 "QBBB$"
#define TYPE_4 "QBBBB$"
#define TYPE_5 "QBBBBB$"
#define ARGS_1 "a"
#define ARGS_2 "a,b"
#define ARGS_3 "a,b,c"
#define ARGS_4 "a,b,c,d"
#define ARGS_5 "a,b,c,d,e"
#define TYPE_8 "QBBBBBBBB$"
#define ARGS_8 "a,b,c,d,e,f,g,h"
/* A count argument must be finite, whole and in range; else the call is invalid input. */
static int count_arg(double value, uint32_t *out) {
    if (!(value >= 0.0 && value <= 4294967295.0) || value != (double)(uint32_t)value) { return 0; }
    *out = (uint32_t)value;
    return 1;
}
/* The C call of one row: converts the arguments, returns the C status and fills res. */
#define UDF_REF(fn, args, out) \
    static int32_t ref_##fn(const double *a, double *res) { \
        double d[8] = {0}; uint32_t u[8] = {0}; \
        for (size_t i = 0; i < (size_t)CAT(N_, args); ++i) { \
            if (((CAT(M_, args) >> i) & 1U) == 0U) { d[i] = a[i]; } \
            else if (count_arg(a[i], &u[i]) == 0) { return RM_PHYSSTATS_INVALID_INPUT; } \
        } \
        CAT(OUT_, out)(fn, CAT(CALL_, args)) \
    }
#endif
UDF(asimov_discovery_z, ASIMOV_DISCOVERY_Z, R2, S, "Median discovery significance; a=s,b=b: expected events; result: Gaussian standard deviations.")
UDF(asimov_discovery_z_unc, ASIMOV_DISCOVERY_Z_UNC, R3, S, "Median discovery significance; a=s,b=b,c=sigma_b: events; result: Gaussian standard deviations.")
UDF(asimov_exclusion_z, ASIMOV_EXCLUSION_Z, R2, S, "Median exclusion significance; a=s,b=b: expected events; result: Gaussian standard deviations.")
UDF(normal_sf, NORMAL_SF, R1, S, "Standard normal upper tail; a=z: standard deviations; result: dimensionless probability.")
UDF(normal_cdf, NORMAL_CDF, R1, S, "Standard normal distribution function; a=z: standard deviations; result: dimensionless probability.")
UDF(z_from_p, Z_FROM_P, R1, S, "One-sided significance; a=p: dimensionless probability; result: Gaussian standard deviations.")
UDF(p_value_from_q, P_VALUE_FROM_Q, R1, A2, "Half-chi-square p-value and significance; a=q: test statistic; result: [p, z].")
UDF(p_value_q_tilde, P_VALUE_Q_TILDE, RR, A2, "Boundary-adjusted p-value and significance; a=q: test statistic,b=mu_over_sigma: ratio; result: [p, z].")
UDF(cls_from_q, CLS_FROM_Q, RR, S, "Asymptotic CLs; a=q,b=q_asimov: test statistics; result: dimensionless ratio.")
UDF(expected_cls_limit, EXPECTED_CLS_LIMIT, R3, S, "Expected CLs upper limit; a=sigma: signal units,b=cl: probability,c=n_sigma: band; result: signal units.")
UDF(gross_vitells_p_global, GROSS_VITELLS_P_GLOBAL, R3, S, "Gross-Vitells global p-value; a=q,c=q_ref: test statistics,b=n_ref: upcrossings; result: probability.")
UDF(trials_factor, TRIALS_FACTOR, R3, S, "Gross-Vitells trials factor; a=q,c=q_ref: test statistics,b=n_ref: upcrossings; result: dimensionless.")
UDF(sidak_p_global, SIDAK_P_GLOBAL, RR, S, "Sidak global p-value; a=p_local: probability,b=trials: count; result: probability.")
UDF(li_ma_z, LI_MA_Z, CCR, S, "Li-Ma significance; a=n_on,b=n_off: events,c=alpha: exposure ratio; result: Gaussian standard deviations.")
UDF(onoff_profile_b, ONOFF_PROFILE_B, CCRR, S, "Profiled background; a=n_on,b=n_off: events,c=tau: exposure ratio,d=s: events; result: events.")
UDF(onoff_q, ONOFF_Q, CCRR, S, "On/off likelihood-ratio statistic; a=n_on,b=n_off: events,c=tau: ratio,d=s: events; result: dimensionless.")
UDF(poisson_pmf, POISSON_PMF, CR, S, "Poisson probability mass; a=n: events,b=mu: expected events; result: probability.")
UDF(poisson_cdf, POISSON_CDF, CR, S, "Poisson distribution function; a=n: events,b=mu: expected events; result: probability.")
UDF(poisson_sf, POISSON_SF, CR, S, "Poisson upper tail above n; a=n: events,b=mu: expected events; result: probability.")
UDF(cls_values, CLS_VALUES, CRR, A3, "CLs values; a=n: events,b=s,c=b: expected events; result: three probabilities.")
UDF(cls_upper_limit, CLS_UPPER_LIMIT, CRR, S, "CLs upper limit; a=n: events,b=b: background events,c=cl: probability; result: signal events.")
UDF(cls_expected_limits, CLS_EXPECTED_LIMITS, RR, A5, "Expected CLs limits; a=b: background events,b=cl: probability; result: five signal limits in events.")
UDF(discovery_p_value, DISCOVERY_P_VALUE, CR, A2, "Counting discovery p-value and significance; a=n,b=b: events; result: [p, z].")
UDF(lr_discovery_z, LR_DISCOVERY_Z, CR, S, "Likelihood-ratio discovery significance; a=n,b=b: events; result: Gaussian standard deviations.")
UDF(discovery_count, DISCOVERY_COUNT, RR, U, "Smallest discovery count; a=b: background events,b=z: Gaussian standard deviations; result: events.")
UDF(fc_acceptance, FC_ACCEPTANCE, R3, U2, "Feldman-Cousins acceptance; a=mu,b=b: expected events,c=cl: probability; result: [low, high] counts.")
UDF(fc_interval, FC_INTERVAL, CRRRR, A2, "Feldman-Cousins interval; a=n: events,b=b: events,c=cl: probability,d=step,e=mu_max: signal events; result: [low, high] events.")
UDF(upper_limit, UPPER_LIMIT, CR, S, "Classical Poisson upper limit; a=n: events,b=cl: probability; result: expected events.")
UDF(lower_limit, LOWER_LIMIT, CR, S, "Classical Poisson lower limit; a=n: events,b=cl: probability; result: expected events.")
UDF(central_interval, CENTRAL_INTERVAL, CR, A2, "Central Poisson interval; a=n: events,b=cl: probability; result: [low, high] expected events.")
UDF(beta_cdf, BETA_CDF, R3, S, "Regularized incomplete beta function; a=x: 0 to 1,b=a_shape,c=b_shape: shape parameters; result: probability.")
UDF(beta_quantile, BETA_QUANTILE, R3, S, "Inverse regularized incomplete beta function; a=p: probability,b=a_shape,c=b_shape: shape parameters; result: 0 to 1.")
UDF(fraction_interval_bayes, FRACTION_INTERVAL_BAYES, CCRRR, A2, "Bayesian fraction interval; a=k: successes,b=n: trials,c=cl: probability,d=prior_a,e=prior_b: shapes; result: [low, high] fractions.")
UDF(fraction_median_bayes, FRACTION_MEDIAN_BAYES, CCRR, S, "Bayesian fraction median; a=k: successes,b=n: trials,c=prior_a,d=prior_b: shapes; result: fraction.")
UDF(fraction_interval_exact, FRACTION_INTERVAL_EXACT, CCR, A2, "Exact (Clopper-Pearson) fraction interval; a=k: successes,b=n: trials,c=cl: probability; result: [low, high] fractions.")
UDF(fraction_interval_wilson, FRACTION_INTERVAL_WILSON, CCR, A2, "Wilson fraction interval; a=k: successes,b=n: trials,c=cl: probability; result: [low, high] fractions.")
UDF(onoff_p_bi, ONOFF_P_BI, CCR, S, "Binomial on/off p-value; a=n_on,b=n_off: events,c=tau: exposure ratio; result: probability.")
UDF(onoff_z_bi, ONOFF_Z_BI, CCR, S, "Binomial on/off significance; a=n_on,b=n_off: events,c=tau: exposure ratio; result: Gaussian standard deviations.")
UDF(fc_gauss_acceptance, FC_GAUSS_ACCEPTANCE, R2, A2, "Bounded Gaussian acceptance; a=m: nonnegative standard deviations,b=cl: probability; result: [low, high] standard deviations.")
UDF(fc_gauss_interval, FC_GAUSS_INTERVAL, R2, A2, "Bounded Gaussian interval; a=x: standard deviations,b=cl: probability; result: [low, high] nonnegative means in standard deviations.")
UDF(fc_gauss_interval_sigma, FC_GAUSS_INTERVAL_SIGMA, R3, A2, "Bounded Gaussian interval; a=x,c=cl: observation and probability,b=sigma: positive measurement uncertainty; result: [low, high] in observation units.")
UDF(count_ratio_interval, COUNT_RATIO_INTERVAL, CCRRRCRR, A2, "Limits of the ratio of two counts; a=a,b=b: counts,c,d: exposures,e=cl: probability,f=method: 0 exact 1 Wilson 2 Bayes,g,h: priors; result: [low, high], high is #N/A when it does not exist.")
UDF(hardness_ratio_interval, HARDNESS_RATIO_INTERVAL, CCRRRCRR, A2, "Limits of the hardness ratio; a=hard,b=soft: counts,c,d: exposures,e=cl: probability,f=method: 0 exact 1 Wilson 2 Bayes,g,h: priors; result: [low, high] from -1 to 1.")

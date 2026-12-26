/* .Call wrappers over the C library of capi/ (ricemath_physstats.h). */
#include <R.h>
#include <Rinternals.h>
#include <string.h>
#include "ricemath_physstats.h"

/* Return list(code, kind, values, field, reason). The R code raises the error. */
static SEXP result(int32_t code, const double *v, int n, const RmPhysstatsErrorDetail *d)
{
    const char *names[] = {"code", "kind", "values", "field", "reason", ""};
    SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
    SEXP values;
    int i, keep;
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(code));
    SET_VECTOR_ELT(out, 1, Rf_mkString(rm_physstats_error_kind_name(code)));
    /* An absent limit (status 6) keeps its values: the missing limit is NaN. */
    keep = code == 0 || (code & 255) == 6;
    values = Rf_allocVector(REALSXP, keep ? n : 0);
    SET_VECTOR_ELT(out, 2, values);
    for (i = 0; keep && i < n; i++)
        REAL(values)[i] = v[i];
    SET_VECTOR_ELT(out, 3, Rf_mkString(code == 0 ? "" : d->field));
    SET_VECTOR_ELT(out, 4, Rf_mkString(code == 0 ? "" : d->reason));
    UNPROTECT(1);
    return out;
}

/* A float prototype converts the double arguments to float. */
#define D(x) Rf_asReal(x)
#define U(x) ((uint32_t)Rf_asReal(x))

#define WRAP(SYM, FN, T, N, PARAMS, ...)                    \
    SEXP SYM PARAMS                                         \
    {                                                       \
        T out[N] = {0};                                     \
        double v[N];                                        \
        RmPhysstatsErrorDetail d = {0};                     \
        int32_t code = FN(__VA_ARGS__, (void *)out, &d);    \
        int i;                                              \
        for (i = 0; i < N; i++)                             \
            v[i] = (double)out[i];                          \
        return result(code, v, N, &d);                      \
    }
#define BOTH(NAME, T64, T32, N, PARAMS, ...)                                          \
    WRAP(w_##NAME, rm_physstats_##NAME, T64, N, PARAMS, __VA_ARGS__)                  \
    WRAP(w_##NAME##_f32, rm_physstats_##NAME##_f32, T32, N, PARAMS, __VA_ARGS__)
#define REALS(NAME, N, PARAMS, ...) BOTH(NAME, double, float, N, PARAMS, __VA_ARGS__)
#define COUNTS(NAME, N, PARAMS, ...) BOTH(NAME, uint32_t, uint32_t, N, PARAMS, __VA_ARGS__)

/* Shapes: real (D) or count (U) inputs, by number of inputs. */
#define D1(NAME, N) REALS(NAME, N, (SEXP a), D(a))
#define D2(NAME, N) REALS(NAME, N, (SEXP a, SEXP b), D(a), D(b))
#define D3(NAME, N) REALS(NAME, N, (SEXP a, SEXP b, SEXP c), D(a), D(b), D(c))
#define UD(NAME, N) REALS(NAME, N, (SEXP a, SEXP b), U(a), D(b))
#define UDD(NAME, N) REALS(NAME, N, (SEXP a, SEXP b, SEXP c), U(a), D(b), D(c))
#define UUDD(NAME, N) REALS(NAME, N, (SEXP a, SEXP b, SEXP c, SEXP e), U(a), U(b), D(c), D(e))

D1(normal_sf, 1) D1(normal_cdf, 1) D1(z_from_p, 1) D1(p_value_from_q, 2)
D2(asimov_discovery_z, 1) D2(asimov_exclusion_z, 1) D2(cls_from_q, 1)
D2(sidak_p_global, 1) D2(p_value_q_tilde, 2) D2(cls_expected_limits, 5)
D3(asimov_discovery_z_unc, 1) D3(expected_cls_limit, 1)
D3(gross_vitells_p_global, 1) D3(trials_factor, 1)
UD(poisson_pmf, 1) UD(poisson_cdf, 1) UD(poisson_sf, 1) UD(lr_discovery_z, 1)
UD(upper_limit, 1) UD(lower_limit, 1) UD(discovery_p_value, 2) UD(central_interval, 2)
UDD(cls_upper_limit, 1) UDD(cls_values, 3)
UUDD(onoff_profile_b, 1) UUDD(onoff_q, 1)
REALS(li_ma_z, 1, (SEXP a, SEXP b, SEXP c), U(a), U(b), D(c))
REALS(fc_interval, 2, (SEXP a, SEXP b, SEXP c, SEXP e, SEXP f), U(a), D(b), D(c), D(e), D(f))
REALS(onoff_p_bi, 1, (SEXP a, SEXP b, SEXP c), U(a), U(b), D(c))
REALS(onoff_z_bi, 1, (SEXP a, SEXP b, SEXP c), U(a), U(b), D(c))
D2(fc_gauss_acceptance, 2) D2(fc_gauss_interval, 2) D3(fc_gauss_interval_sigma, 2)
COUNTS(discovery_count, 1, (SEXP a, SEXP b), D(a), D(b))
COUNTS(fc_acceptance, 2, (SEXP a, SEXP b, SEXP c), D(a), D(b), D(c))

D3(beta_cdf, 1) D3(beta_quantile, 1)
REALS(fraction_interval_exact, 2, (SEXP a, SEXP b, SEXP c), U(a), U(b), D(c))
REALS(fraction_interval_wilson, 2, (SEXP a, SEXP b, SEXP c), U(a), U(b), D(c))
REALS(fraction_interval_bayes, 2, (SEXP a, SEXP b, SEXP c, SEXP e, SEXP f), U(a), U(b), D(c), D(e), D(f))
REALS(fraction_median_bayes, 1, (SEXP a, SEXP b, SEXP c, SEXP e), U(a), U(b), D(c), D(e))

/* Ratio limits: the inputs are two counts, two exposures, cl, a method code and two priors. */
#define RATIO_ARGS (SEXP a, SEXP b, SEXP c, SEXP e, SEXP f, SEXP g, SEXP h, SEXP k)
#define RATIO_CALL U(a), U(b), D(c), D(e), D(f), U(g), D(h), D(k)
REALS(count_ratio_interval, 2, RATIO_ARGS, RATIO_CALL)
REALS(hardness_ratio_interval, 2, RATIO_ARGS, RATIO_CALL)

/* Array inputs: numeric vectors, checked by the R code. A float prototype converts the model to float. */
static uint32_t *to_counts(SEXP x)
{
    R_xlen_t i, n = Rf_xlength(x);
    uint32_t *c = (uint32_t *)R_alloc(n ? (size_t)n : 1, sizeof(uint32_t));
    for (i = 0; i < n; i++)
        c[i] = (uint32_t)REAL(x)[i];
    return c;
}

static float *to_floats(SEXP x)
{
    R_xlen_t i, n = Rf_xlength(x);
    float *m = (float *)R_alloc(n ? (size_t)n : 1, sizeof(float));
    for (i = 0; i < n; i++)
        m[i] = (float)REAL(x)[i];
    return m;
}

SEXP w_cash(SEXP c, SEXP m)
{
    double out = 0, v;
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_cash(to_counts(c), REAL(m), (size_t)Rf_xlength(m), &out, &d);
    v = out;
    return result(code, &v, 1, &d);
}
SEXP w_cash_f32(SEXP c, SEXP m)
{
    float out = 0;
    double v;
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_cash_f32(to_counts(c), to_floats(m), (size_t)Rf_xlength(m), &out, &d);
    v = out;
    return result(code, &v, 1, &d);
}
SEXP w_cstat(SEXP c, SEXP m)
{
    double out = 0, v;
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_cstat(to_counts(c), REAL(m), (size_t)Rf_xlength(m), &out, &d);
    v = out;
    return result(code, &v, 1, &d);
}
SEXP w_cstat_f32(SEXP c, SEXP m)
{
    float out = 0;
    double v;
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_cstat_f32(to_counts(c), to_floats(m), (size_t)Rf_xlength(m), &out, &d);
    v = out;
    return result(code, &v, 1, &d);
}
SEXP w_cstat_expected(SEXP m)
{
    double out[2] = {0, 0};
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_cstat_expected(REAL(m), (size_t)Rf_xlength(m), &out, &d);
    return result(code, out, 2, &d);
}
SEXP w_cstat_expected_f32(SEXP m)
{
    float out[2] = {0, 0};
    double v[2];
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_cstat_expected_f32(to_floats(m), (size_t)Rf_xlength(m), &out, &d);
    v[0] = out[0];
    v[1] = out[1];
    return result(code, v, 2, &d);
}
SEXP w_wstat(SEXP on, SEXP off, SEXP tau, SEXP m)
{
    double out = 0, v;
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_wstat(to_counts(on), to_counts(off), REAL(m), (size_t)Rf_xlength(m), D(tau), &out, &d);
    v = out;
    return result(code, &v, 1, &d);
}
SEXP w_wstat_f32(SEXP on, SEXP off, SEXP tau, SEXP m)
{
    float out = 0;
    double v;
    RmPhysstatsErrorDetail d = {0};
    int32_t code = rm_physstats_wstat_f32(to_counts(on), to_counts(off), to_floats(m), (size_t)Rf_xlength(m), (float)D(tau), &out, &d);
    v = out;
    return result(code, &v, 1, &d);
}

SEXP w_version(void) { return Rf_mkString(rm_physstats_version()); }

/* Uncertain inputs: one entry over the double _propagate exports of the optional header. */
#include "ricemath_phys_stats_uncertain.h"

typedef struct { const char *name; void *fn; int counts, reals, outs; } Prop;
#define P(NAME, C, R, O) {#NAME, (void *)rm_phys_stats_##NAME##_propagate, C, R, O},
static const Prop props[] = {
    P(normal_sf, 0, 1, 1) P(normal_cdf, 0, 1, 1) P(z_from_p, 0, 1, 1) P(p_value_from_q, 0, 1, 2)
    P(asimov_discovery_z, 0, 2, 1) P(asimov_exclusion_z, 0, 2, 1) P(cls_from_q, 0, 2, 1)
    P(sidak_p_global, 0, 2, 1) P(p_value_q_tilde, 0, 2, 2) P(cls_expected_limits, 0, 2, 5)
    P(asimov_discovery_z_unc, 0, 3, 1) P(expected_cls_limit, 0, 3, 1)
    P(gross_vitells_p_global, 0, 3, 1) P(trials_factor, 0, 3, 1)
    P(poisson_pmf, 1, 1, 1) P(poisson_cdf, 1, 1, 1) P(poisson_sf, 1, 1, 1) P(lr_discovery_z, 1, 1, 1)
    P(upper_limit, 1, 1, 1) P(lower_limit, 1, 1, 1) P(discovery_p_value, 1, 1, 2)
    P(central_interval, 1, 1, 2) P(cls_upper_limit, 1, 2, 1) P(cls_values, 1, 2, 3)
    P(onoff_profile_b, 2, 2, 1) P(onoff_q, 2, 2, 1) P(li_ma_z, 2, 1, 1) P(fc_interval, 1, 4, 2)
};

typedef int32_t (*F0)(const double *, const double *, const double *, rm_measured_out *, double *, RmPhysstatsErrorDetail *);
typedef int32_t (*F1)(uint32_t, const double *, const double *, const double *, rm_measured_out *, double *, RmPhysstatsErrorDetail *);
typedef int32_t (*F2)(uint32_t, uint32_t, const double *, const double *, const double *, rm_measured_out *, double *, RmPhysstatsErrorDetail *);

/* Return list(code, kind, field, reason, value, std_dev, note, text, grad). */
SEXP w_propagate(SEXP name, SEXP counts, SEXP values, SEXP devs, SEXP corr)
{
    const char *names[] = {"code", "kind", "field", "reason", "value", "std_dev", "note", "text", "grad", ""};
    const char *want = CHAR(STRING_ELT(name, 0));
    const Prop *p = NULL;
    rm_measured_out out[5];
    double grad[20] = {0};
    RmPhysstatsErrorDetail d = {0};
    const double *c = Rf_isNull(corr) ? NULL : REAL(corr);
    uint32_t n0 = Rf_length(counts) > 0 ? (uint32_t)REAL(counts)[0] : 0;
    uint32_t n1 = Rf_length(counts) > 1 ? (uint32_t)REAL(counts)[1] : 0;
    int32_t code;
    int i, k;
    SEXP res, value, dev, note, text, g;
    for (i = 0; i < (int)(sizeof props / sizeof props[0]); i++)
        if (strcmp(props[i].name, want) == 0)
            p = &props[i];
    if (p == NULL || Rf_length(values) != p->reals || Rf_length(counts) != p->counts)
        Rf_error("physstats: unknown propagate entry");
    if (p->counts == 0)
        code = ((F0)p->fn)(REAL(values), REAL(devs), c, out, grad, &d);
    else if (p->counts == 1)
        code = ((F1)p->fn)(n0, REAL(values), REAL(devs), c, out, grad, &d);
    else
        code = ((F2)p->fn)(n0, n1, REAL(values), REAL(devs), c, out, grad, &d);
    res = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(code));
    SET_VECTOR_ELT(res, 1, Rf_mkString(rm_physstats_error_kind_name(code)));
    SET_VECTOR_ELT(res, 2, Rf_mkString(code == 0 ? "" : d.field));
    SET_VECTOR_ELT(res, 3, Rf_mkString(code == 0 ? "" : d.reason));
    value = PROTECT(Rf_allocVector(REALSXP, code == 0 ? p->outs : 0));
    dev = PROTECT(Rf_allocVector(REALSXP, code == 0 ? p->outs : 0));
    note = PROTECT(Rf_allocVector(INTSXP, code == 0 ? p->outs : 0));
    text = PROTECT(Rf_allocVector(STRSXP, code == 0 ? p->outs : 0));
    g = PROTECT(Rf_allocVector(REALSXP, code == 0 ? p->outs * p->reals : 0));
    for (k = 0; code == 0 && k < p->outs; k++) {
        REAL(value)[k] = out[k].value;
        REAL(dev)[k] = out[k].std_dev;
        INTEGER(note)[k] = out[k].note;
        SET_STRING_ELT(text, k, Rf_mkChar(out[k].note ? rm_phys_stats_note_text(out[k].note) : ""));
    }
    for (k = 0; code == 0 && k < p->outs * p->reals; k++)
        REAL(g)[k] = grad[k];
    SET_VECTOR_ELT(res, 4, value);
    SET_VECTOR_ELT(res, 5, dev);
    SET_VECTOR_ELT(res, 6, note);
    SET_VECTOR_ELT(res, 7, text);
    SET_VECTOR_ELT(res, 8, g);
    UNPROTECT(6);
    return res;
}

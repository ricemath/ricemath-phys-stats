/* .Call wrappers over the C library of capi/ (ricemath_physstats.h). */
#include <R.h>
#include <Rinternals.h>
#include "ricemath_physstats.h"

/* Return list(code, kind, values, field, reason). The R code raises the error. */
static SEXP result(int32_t code, const double *v, int n, const RmPhysstatsErrorDetail *d)
{
    const char *names[] = {"code", "kind", "values", "field", "reason", ""};
    SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
    SEXP values;
    int i;
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(code));
    SET_VECTOR_ELT(out, 1, Rf_mkString(rm_physstats_error_kind_name(code)));
    values = Rf_allocVector(REALSXP, code == 0 ? n : 0);
    SET_VECTOR_ELT(out, 2, values);
    for (i = 0; code == 0 && i < n; i++)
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

REALS(normal_sf, 1, (SEXP a), D(a))
REALS(normal_cdf, 1, (SEXP a), D(a))
REALS(z_from_p, 1, (SEXP a), D(a))
REALS(p_value_from_q, 2, (SEXP a), D(a))
REALS(asimov_discovery_z, 1, (SEXP a, SEXP b), D(a), D(b))
REALS(asimov_exclusion_z, 1, (SEXP a, SEXP b), D(a), D(b))
REALS(cls_from_q, 1, (SEXP a, SEXP b), D(a), D(b))
REALS(sidak_p_global, 1, (SEXP a, SEXP b), D(a), D(b))
REALS(p_value_q_tilde, 2, (SEXP a, SEXP b), D(a), D(b))
REALS(cls_expected_limits, 5, (SEXP a, SEXP b), D(a), D(b))
REALS(asimov_discovery_z_unc, 1, (SEXP a, SEXP b, SEXP c), D(a), D(b), D(c))
REALS(expected_cls_limit, 1, (SEXP a, SEXP b, SEXP c), D(a), D(b), D(c))
REALS(gross_vitells_p_global, 1, (SEXP a, SEXP b, SEXP c), D(a), D(b), D(c))
REALS(trials_factor, 1, (SEXP a, SEXP b, SEXP c), D(a), D(b), D(c))
REALS(poisson_pmf, 1, (SEXP a, SEXP b), U(a), D(b))
REALS(poisson_cdf, 1, (SEXP a, SEXP b), U(a), D(b))
REALS(poisson_sf, 1, (SEXP a, SEXP b), U(a), D(b))
REALS(lr_discovery_z, 1, (SEXP a, SEXP b), U(a), D(b))
REALS(upper_limit, 1, (SEXP a, SEXP b), U(a), D(b))
REALS(lower_limit, 1, (SEXP a, SEXP b), U(a), D(b))
REALS(discovery_p_value, 2, (SEXP a, SEXP b), U(a), D(b))
REALS(central_interval, 2, (SEXP a, SEXP b), U(a), D(b))
REALS(cls_upper_limit, 1, (SEXP a, SEXP b, SEXP c), U(a), D(b), D(c))
REALS(cls_values, 3, (SEXP a, SEXP b, SEXP c), U(a), D(b), D(c))
REALS(li_ma_z, 1, (SEXP a, SEXP b, SEXP c), U(a), U(b), D(c))
REALS(onoff_profile_b, 1, (SEXP a, SEXP b, SEXP c, SEXP e), U(a), U(b), D(c), D(e))
REALS(onoff_q, 1, (SEXP a, SEXP b, SEXP c, SEXP e), U(a), U(b), D(c), D(e))
REALS(fc_interval, 2, (SEXP a, SEXP b, SEXP c, SEXP e, SEXP f), U(a), D(b), D(c), D(e), D(f))
COUNTS(discovery_count, 1, (SEXP a, SEXP b), D(a), D(b))
COUNTS(fc_acceptance, 2, (SEXP a, SEXP b, SEXP c), D(a), D(b), D(c))

SEXP w_version(void) { return Rf_mkString(rm_physstats_version()); }

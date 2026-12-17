/* .Call wrappers over the C library of capi/ (ricemath_physstats.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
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
    static SEXP SYM PARAMS                                  \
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

static SEXP w_version(void) { return Rf_mkString(rm_physstats_version()); }

#define E(NAME, N)                                   \
    {"w_" #NAME, (DL_FUNC)&w_##NAME, N},             \
    {"w_" #NAME "_f32", (DL_FUNC)&w_##NAME##_f32, N}

static const R_CallMethodDef calls[] = {
    E(normal_sf, 1), E(normal_cdf, 1), E(z_from_p, 1), E(p_value_from_q, 1),
    E(asimov_discovery_z, 2), E(asimov_exclusion_z, 2), E(cls_from_q, 2),
    E(sidak_p_global, 2), E(p_value_q_tilde, 2), E(cls_expected_limits, 2),
    E(asimov_discovery_z_unc, 3), E(expected_cls_limit, 3),
    E(gross_vitells_p_global, 3), E(trials_factor, 3), E(poisson_pmf, 2),
    E(poisson_cdf, 2), E(poisson_sf, 2), E(lr_discovery_z, 2), E(upper_limit, 2),
    E(lower_limit, 2), E(discovery_p_value, 2), E(central_interval, 2),
    E(cls_upper_limit, 3), E(cls_values, 3), E(li_ma_z, 3), E(onoff_profile_b, 4),
    E(onoff_q, 4), E(fc_interval, 5), E(discovery_count, 2), E(fc_acceptance, 3),
    {"w_version", (DL_FUNC)&w_version, 0},
    {NULL, NULL, 0}};

void R_init_physstats(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}

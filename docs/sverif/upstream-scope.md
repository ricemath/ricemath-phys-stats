# Upstream distribution scope

This is an explicit exclusion list for the release 0.1 comparison (D1.8), not a change to PLAN.md.
The library implements counting-experiment statistics, rather than the complete scipy distribution API.
The installed scipy 1.16.3 was queried by `dir()` and `callable()`; no scipy source was read.

| Distribution | In scope through release 0.1 functions | Excluded methods |
|---|---|---|
| poisson | pmf, cdf, sf; ppf through the expected-limit quantile calculation | entropy, expect, freeze, generic_moment, interval, isf, logcdf, logpmf, logsf, mean, median, moment, nnlf, rvs, stats, std, support, var, vecentropy |
| norm | cdf, sf, isf through normal_cdf, normal_sf, z_from_p | entropy, expect, fit, fit_loc_scale, freeze, generic_moment, interval, logcdf, logpdf, logsf, mean, median, moment, nnlf, pdf, ppf, rvs, stats, std, support, var, vecentropy |
| chi2 | cdf, sf, ppf, isf only as independent oracle operations for limits and asymptotic tests | entropy, expect, fit, fit_loc_scale, freeze, generic_moment, interval, logcdf, logpdf, logsf, mean, median, moment, nnlf, pdf, rvs, stats, std, support, var, vecentropy |

The excluded methods are general distribution utilities, density/logarithm interfaces, moments,
random generation or fitting. They are not additional release 0.1 public functions. In particular,
using chi-square in route X does not put the entire distribution API in the library's scope.

General profile-likelihood fitting is already excluded in PLAN.md scope adjustment 2: it requires
many nuisance parameters and a minimizer. The closed on/off profile and asymptotic helpers remain in scope.
PLAN.md is not an allowed edit for this task, so this document records the exclusion inventory separately.

Reproduce the inventory without reading upstream source:

```sh
python3 -I - <<'PY'
import scipy.stats as stats
for name in ('poisson', 'norm', 'chi2'):
    distribution = getattr(stats, name)
    print(name, sorted(method for method in dir(distribution)
                       if not method.startswith('_') and callable(getattr(distribution, method))))
PY
```

This inventory describes the installed version only. It does not certify the newer versions named
in the original provenance record, nor compare any missing paper.

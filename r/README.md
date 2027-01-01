# physstats, for R
**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count, the strength of the evidence, and limits on the signal. The R package `physstats` gives you this in R.

[Source folder](https://github.com/ricemath/ricemath-phys-stats/tree/main/r)
## Install
If the registry does not have this version, build it from a checkout of the repository. You need R, a C compiler, GNU make and Rust 1.85 or later. These steps are tested on Linux.
```sh
git clone https://github.com/ricemath/ricemath-phys-stats.git
cd ricemath-phys-stats
cargo build --release -p ricemath-phys-stats-capi
RICEMATH_PHYSSTATS_ROOT="$PWD" R CMD INSTALL r
```
## Example
You counted 10 events. The background should give only 3.2.
<!-- example -->
```r
library(physstats)
result <- discovery_p_value(10, 3.2)
cat(sprintf("p = %.6f\n", result[["p"]]))
cat(sprintf("z = %.3f\n", result[["z"]]))
```
The output is:
<!-- example output -->
```text
p = 0.001762
z = 2.918
```
## Example: a fraction and a fit
You counted 3 successes in 10 trials. Give the Wilson range at 90 percent, then test counts against a model.
<!-- fraction example -->
```r
library(physstats)
w <- fraction_interval_wilson(3, 10, 0.9)
cat(sprintf("wilson = %.4f to %.4f\n", w[["low"]], w[["high"]]))
cat(sprintf("cstat = %.4f\n", cstat(c(3, 0, 12, 5), c(2.5, 1.25, 9, 6.5))))
cat(sprintf("wstat = %.4f\n", wstat(c(10, 3, 0, 7), c(20, 4, 5, 0), 2, c(3, 1, 0, 2.5))))
```
The output is:
<!-- fraction example output -->
```text
wilson = 0.1269 to 0.5583
cstat = 3.8747
wstat = 10.0274
```
## How to read an error
A function that cannot give a result stops with an R error. R keeps running. The class of the error is `physstats_invalid_input` (an input is not allowed; the `field` of the error is its name) or `physstats_no_value` (no result exists for these inputs). Each error also has the class `physstats_error`:
```r
answer <- tryCatch(normal_sf(NaN), physstats_error = function(e) e)
conditionMessage(answer)
answer$field
```
## Functions
Each input is one number. Counts are whole numbers. Each function also takes `single = TRUE`, which calculates with 32-bit numbers. `physstats_version()` gives the version. An input outside its range, or not a finite number, is not allowed.

| Call | Inputs and units | Result |
| --- | --- | --- |
| `normal_sf(z)`, `normal_cdf(z)` | `z` in standard deviations, not NaN | upper-tail, lower-tail probability |
| `z_from_p(p)` | probability above 0, below 1 | `z`, in standard deviations |
| `poisson_pmf(n, mu)`, `poisson_cdf(n, mu)`, `poisson_sf(n, mu)` | count `n` 0 to 1,000,000; expected count `mu` 0 to 10,000,000 | probability of exactly `n`, `n` or fewer, `n` or more |
| `upper_limit(n, cl)`, `lower_limit(n, cl)` | count `n` 0 to 1,000,000; confidence level `cl` above 0, below 1 | limit of the mean, expected count |
| `central_interval(n, cl)` | as for `upper_limit` | `low`, `high`, expected counts |
| `asimov_discovery_z(s, b)`, `asimov_exclusion_z(s, b)` | expected signal `s` 0 or more; expected background `b` above 0 | expected significance, standard deviations |
| `asimov_discovery_z_unc(s, b, sigma_b)` | `sigma_b`, uncertainty of `b`, 0 or more | expected significance, standard deviations |
| `discovery_p_value(n, b)` | count `n` 1 to 1,000,000; `b` above 0, up to 10,000,000 | `p`, and `z` in standard deviations |
| `lr_discovery_z(n, b)` | count `n` 0 to 1,000,000; `b` above 0, up to 10,000,000 | `z`, negative when `n` is below `b` |
| `discovery_count(b, z)` | `b` above 0, up to 10,000,000; `z` above 0, standard deviations | smallest whole count that reaches `z` |
| `cls_values(n, s, b)` | count `n`; expected counts `s`, `b` with `s + b` up to 10,000,000 | `clsb` (CLs+b), `clb` (CLb), `cls` (CLs) |
| `cls_upper_limit(n, b, cl)` | count `n`; `b` 0 to 10,000,000; `cl` above 0, below 1 | upper limit of the signal, expected count |
| `cls_expected_limits(b, cl)` | `b` above 0, up to 10,000,000 | `minus2`, `minus1`, `median`, `plus1`, `plus2`, expected counts |
| `fc_acceptance(mu, b, cl)` | expected counts, `mu + b` up to 10,000,000 | accepted counts from `low` to `high` |
| `fc_interval(n, b, cl, step, mu_max)` | `step` above 0; `mu_max / step` up to 1,000,000 | signal values `low`, `high` |
| `p_value_from_q(q)` | test statistic `q`, 0 or more | `p`, `z` |
| `p_value_q_tilde(q, mu_over_sigma)` | `q` 0 or more; signal divided by its spread, above 0 | `p`, `z` |
| `cls_from_q(q, q_asimov)` | test statistics, 0 or more | CLs, 0 to 1 |
| `expected_cls_limit(sigma, cl, n_sigma)` | `sigma` above 0; `n_sigma`, band in standard deviations | expected limit, unit of `sigma` |
| `li_ma_z(n_on, n_off, alpha)` | counts; signal exposure over control exposure, above 0 | significance, standard deviations |
| `onoff_profile_b(n_on, n_off, tau, s)` | counts; control over signal exposure `tau` above 0; signal `s` 0 or more | fitted background, expected count |
| `onoff_q(n_on, n_off, tau, s)` | as for `onoff_profile_b` | test statistic `q`, 0 or more |
| `gross_vitells_p_global(q, n_ref, q_ref)` | peak statistic `q`; up-crossings `n_ref` at level `q_ref`; 0 or more | global p-value bound, not cut at 1 |
| `trials_factor(q, n_ref, q_ref)` | as for `gross_vitells_p_global` | global over local p-value |
| `sidak_p_global(p_local, trials)` | `p_local` 0 to 1; `trials` 1 or more | global p-value, 0 to 1 |
| `beta_cdf(x, a, b)` | `x` 0 to 1; shapes `a` and `b` above 0 | regularized incomplete beta, 0 to 1 |
| `beta_quantile(p, a, b)` | `p` 0 to 1; shapes `a` and `b` above 0 | `x` from 0 to 1 |
| `fraction_interval_bayes(k, n, cl, prior_a, prior_b)` | `k` successes 0 to `n`; `n` trials; `cl` above 0, below 1; prior shapes above 0 | named pair `low`, `high`, fractions |
| `fraction_median_bayes(k, n, prior_a, prior_b)` | as for `fraction_interval_bayes`, no `cl` | fraction, 0 to 1 |
| `fraction_interval_exact(k, n, cl)` | `k`, `n`, `cl` as above | named pair `low`, `high`, fractions |
| `fraction_interval_wilson(k, n, cl)` | `k`, `n`, `cl` as above | named pair `low`, `high`, fractions |
| `count_ratio_interval(a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b)` | `a`, `b` whole counts; exposures above 0; `cl` above 0, below 1; `method` `"exact"`, `"wilson"` or `"bayes"` (or 0, 1, 2); priors above 0, used by `"bayes"` only | named pair `low`, `high` with the attribute `kind` |
| `hardness_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b)` | as for `count_ratio_interval` | named pair `low`, `high`, inside -1 to 1, with the attribute `kind` |
| `cash(counts, model)` | `counts`, whole numbers; `model`, expected counts above 0; same length | Cash statistic |
| `cstat(counts, model)` | as for `cash` | C statistic, 0 for a perfect fit |
| `cstat_expected(model)` | `model`, expected counts above 0 | named pair `mean`, `variance` |
| `wstat(on_counts, off_counts, tau, model_signal)` | whole counts and `model_signal` 0 or more, same length; `tau` above 0 | W statistic, 0 or more |

### normal_sf
**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.
### normal_cdf
**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.
### z_from_p
**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.
### poisson_pmf
**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.
### poisson_cdf
**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.
### poisson_sf
**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.
### upper_limit
**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.
### lower_limit
**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.
### central_interval
**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.
### asimov_discovery_z
**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.
### asimov_discovery_z_unc
**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.
### asimov_exclusion_z
**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.
### discovery_p_value
**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.
### lr_discovery_z
**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.
### discovery_count
**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.
### cls_values
**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.
### cls_upper_limit
**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.
### cls_expected_limits
**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.
### fc_acceptance
**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.
### fc_interval
**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.
### p_value_from_q
**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.
### p_value_q_tilde
**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.
### cls_from_q
**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.
### expected_cls_limit
**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.
### li_ma_z
**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.
### onoff_profile_b
**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.
### onoff_q
**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.
### gross_vitells_p_global
**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.
### trials_factor
**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.
### sidak_p_global
**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.
### beta_cdf
**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.
### beta_quantile
**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.
### fraction_interval_bayes
**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.
### fraction_median_bayes
**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.
### fraction_interval_exact
**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.
### fraction_interval_wilson
**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.
### count_ratio_interval
**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

The upper limit may not exist, for example when `b` is 0 with the `"exact"` method. Then `high` is `NA_real_` and `attr(result, "kind")` is `"absent_limit"`. It is never a large number. When both limits exist the kind is `"ok"`.
### hardness_ratio_interval
**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

Both limits always exist, so the kind is `"ok"`. The upper limit is 1 when the rate ratio has no upper limit.
### cash
**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.
### cstat
**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.
### cstat_expected
**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.
### wstat
**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

### onoff_p_bi
**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.
### onoff_z_bi
**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.
### fc_gauss_acceptance
**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.
### fc_gauss_interval
**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.
### fc_gauss_interval_sigma
**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

Not in this language: onoff_profile_b_batch, batch_kernel

## Numbers with uncertainty
The calls above take plain numbers. The same functions also take a number with an uncertainty. Plain calls do not change: they keep their signatures, errors, return types and result bits, and the package has no `Imports` entry. The name of the function and the order of the inputs are the same. An uncertain input is an object of S3 class `uncertain` with the helpers `nominal()` and `std_dev()` and the operators `+`, `-` and `*`. This program shows both calls side by side with a small class that has one independent source:
<!-- uncertain example -->
```r
library(physstats)
measured <- function(nominal, std_dev) structure(list(nominal = nominal, std_dev = std_dev), class = "uncertain")
nominal <- function(x) x$nominal
std_dev <- function(x) abs(x$std_dev)
Ops.uncertain <- function(e1, e2) {
  a <- if (inherits(e1, "uncertain")) e1 else measured(e1, 0)
  b <- if (inherits(e2, "uncertain")) e2 else measured(e2, 0)
  v <- get(.Generic)(a$nominal, b$nominal)
  s <- switch(.Generic, "+" = a$std_dev + b$std_dev, "-" = a$std_dev - b$std_dev,
              "*" = a$nominal * b$std_dev + b$nominal * a$std_dev)
  measured(v, s)
}
plain <- asimov_discovery_z(10, 100)
uncertain <- asimov_discovery_z(measured(10, 0.5), 100)
cat(sprintf("plain     z = %.6f\n", plain))
cat(sprintf("uncertain z = %.6f +/- %.6f\n", nominal(uncertain), std_dev(uncertain)))
```
The output is:
<!-- uncertain example output -->
```text
plain     z = 0.983992
uncertain z = 0.983992 +/- 0.048430
```
The nominal value has the bits of the plain result. One uncertain input used in two calls keeps its correlation, so the difference of the results has the combined derivative's deviation. An error names `std_dev` or the input, and near a corner or an input limit the call gives the full result with a warning of class `near_limit`. Counts and batch lists must stay plain. The functions in scope are on [the scope page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/uncertainty-scope.md).

## More on numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes
- 0.1.1: first version of the R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

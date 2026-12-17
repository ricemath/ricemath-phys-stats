# physstats, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#vb)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count, the strength of the evidence, and limits on the signal. The R package `physstats` gives you this in R.

[Source folder](https://github.com/ricemath/ricemath-phys-stats/tree/main/r)

## Install

The package is not on CRAN. Build it from a checkout of the repository. You need R, a C compiler, GNU make and Rust 1.85 or later. These steps are tested on Linux.

```sh
git clone https://github.com/ricemath/ricemath-phys-stats.git
cd ricemath-phys-stats
cargo build --release -p ricemath-phys-stats-capi
RICEMATH_PHYSSTATS_ROOT="$PWD" R CMD INSTALL r
```

## Example

You counted 12 events. The background should give only 4.

<!-- example -->
```r
library(physstats)
result <- discovery_p_value(12, 4)
cat(sprintf("p = %.6f\n", result[["p"]]))
cat(sprintf("z = %.3f\n", result[["z"]]))
cat(sprintf("signal limit = %.3f\n", cls_upper_limit(12, 4, 0.95)))
```

The output is:

<!-- example output -->
```text
p = 0.000915
z = 3.117
signal limit = 0.000
```

## How to read an error

A function that cannot give a result stops with an R error. R keeps running. The error has one of these classes:

- `physstats_invalid_input`: an input is not allowed. The `field` of the error is the name of that input.
- `physstats_no_value`: the inputs are allowed, but no result exists for them.

Each error also has the class `physstats_error`. Catch it like this:

```r
answer <- tryCatch(normal_sf(NaN), physstats_error = function(e) e)
conditionMessage(answer)
answer$field
```

## Functions

Each input is one number. Counts are whole numbers. Each function also takes `single = TRUE`, which calculates with 32-bit numbers. The function `physstats_version()` gives the version.

In the lists below, "Invalid input" means that an input is outside its range or is not a finite number.

### normal_sf

`normal_sf(z)`

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- Inputs: `z`, in standard deviations, any number that is not NaN.
- Result: the upper-tail probability, from 0 to 1.

### normal_cdf

`normal_cdf(z)`

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- Inputs: `z`, in standard deviations, any number that is not NaN.
- Result: the lower-tail probability, from 0 to 1.

### z_from_p

`z_from_p(p)`

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- Inputs: `p`, a probability, above 0 and below 1.
- Result: the significance `z`, in standard deviations.

### poisson_pmf

`poisson_pmf(n, mu)`

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- Inputs: `n`, a count, 0 to 1,000,000. `mu`, an expected count, 0 to 10,000,000.
- Result: the probability of exactly `n` events.

### poisson_cdf

`poisson_cdf(n, mu)`

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- Inputs: `n` and `mu`, as for `poisson_pmf`.
- Result: the probability of `n` events or fewer.

### poisson_sf

`poisson_sf(n, mu)`

**In plain words:** Tells you how likely it is to count more than `n` events when you expect `mu`. You need it to judge a count against a known average.

- Inputs: `n` and `mu`, as for `poisson_pmf`.
- Result: the probability of more than `n` events.

### upper_limit

`upper_limit(n, cl)`

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- Inputs: `n`, a count, 0 to 1,000,000. `cl`, a confidence level as a fraction, above 0 and below 1.
- Result: the upper limit of the mean, as an expected count.

### lower_limit

`lower_limit(n, cl)`

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- Inputs: `n` and `cl`, as for `upper_limit`.
- Result: the lower limit of the mean, as an expected count.

### central_interval

`central_interval(n, cl)`

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- Inputs: `n` and `cl`, as for `upper_limit`.
- Result: `low` and `high`, as expected counts.

### asimov_discovery_z

`asimov_discovery_z(s, b)`

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- Inputs: `s`, expected signal count, 0 or more. `b`, expected background count, above 0.
- Result: the expected discovery significance, in standard deviations.

### asimov_discovery_z_unc

`asimov_discovery_z_unc(s, b, sigma_b)`

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- Inputs: `s` and `b` as above. `sigma_b`, uncertainty of the background count, 0 or more.
- Result: the expected discovery significance, in standard deviations.

### asimov_exclusion_z

`asimov_exclusion_z(s, b)`

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- Inputs: `s`, 0 or more. `b`, above 0. Both are expected counts.
- Result: the expected exclusion significance, in standard deviations.

### discovery_p_value

`discovery_p_value(n, b)`

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- Inputs: `n`, a count, 1 to 1,000,000. `b`, expected background count, above 0, up to 10,000,000.
- Result: `p`, the p-value, and `z`, the significance in standard deviations.

### lr_discovery_z

`lr_discovery_z(n, b)`

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- Inputs: `n`, a count, 0 to 1,000,000. `b`, expected background count, above 0, up to 10,000,000.
- Result: the significance in standard deviations. It is negative when `n` is below `b`.

### discovery_count

`discovery_count(b, z)`

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- Inputs: `b`, expected background count, above 0, up to 10,000,000. `z`, in standard deviations, above 0.
- Result: the smallest whole count that reaches the significance.

### cls_values

`cls_values(n, s, b)`

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- Inputs: `n`, a count. `s` and `b`, expected counts, 0 or more, with `s + b` at most 10,000,000.
- Result: the probabilities `clsb` (CLs+b), `clb` (CLb) and `cls` (CLs).

### cls_upper_limit

`cls_upper_limit(n, b, cl)`

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- Inputs: `n`, a count. `b`, expected background count, 0 to 10,000,000. `cl`, above 0 and below 1.
- Result: the upper limit of the signal, as an expected count.

### cls_expected_limits

`cls_expected_limits(b, cl)`

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- Inputs: `b`, expected background count, above 0, up to 10,000,000. `cl`, above 0 and below 1.
- Result: five limits as expected counts: `minus2`, `minus1`, `median`, `plus1`, `plus2`.

### fc_acceptance

`fc_acceptance(mu, b, cl)`

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- Inputs: `mu` and `b`, expected counts, 0 or more, with `mu + b` at most 10,000,000. `cl`, above 0 and below 1.
- Result: the counts `low` and `high`. Counts between them are accepted.

### fc_interval

`fc_interval(n, b, cl, step, mu_max)`

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- Inputs: `n`, a count. `b`, expected background count. `cl`, above 0 and below 1. `step`, spacing of the signal values, above 0. `mu_max`, largest signal value, with `mu_max / step` at most 1,000,000.
- Result: the signal values `low` and `high`.

### p_value_from_q

`p_value_from_q(q)`

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- Inputs: `q`, a test statistic, 0 or more.
- Result: `p` and `z`.

### p_value_q_tilde

`p_value_q_tilde(q, mu_over_sigma)`

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- Inputs: `q`, 0 or more. `mu_over_sigma`, tested signal divided by its spread, above 0.
- Result: `p` and `z`.

### cls_from_q

`cls_from_q(q, q_asimov)`

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- Inputs: `q` and `q_asimov`, test statistics, 0 or more.
- Result: CLs, from 0 to 1.

### expected_cls_limit

`expected_cls_limit(sigma, cl, n_sigma)`

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- Inputs: `sigma`, spread of the signal estimate, above 0. `cl`, above 0 and below 1. `n_sigma`, band in standard deviations from the median.
- Result: the expected limit, in the unit of `sigma`.

### li_ma_z

`li_ma_z(n_on, n_off, alpha)`

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- Inputs: `n_on` and `n_off`, counts. `alpha`, signal exposure divided by control exposure, above 0.
- Result: the significance in standard deviations.

### onoff_profile_b

`onoff_profile_b(n_on, n_off, tau, s)`

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- Inputs: `n_on` and `n_off`, counts. `tau`, control exposure divided by signal exposure, above 0. `s`, signal count, 0 or more.
- Result: the fitted background in the signal region, as an expected count.

### onoff_q

`onoff_q(n_on, n_off, tau, s)`

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- Inputs: as for `onoff_profile_b`.
- Result: the test statistic `q`, 0 or more.

### gross_vitells_p_global

`gross_vitells_p_global(q, n_ref, q_ref)`

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- Inputs: `q`, test statistic of the peak. `n_ref`, expected number of up-crossings at the level `q_ref`. `q_ref`, reference level. All are 0 or more.
- Result: the global p-value bound. It is not cut at 1.

### trials_factor

`trials_factor(q, n_ref, q_ref)`

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- Inputs: as for `gross_vitells_p_global`.
- Result: the ratio of the global p-value to the local p-value.

### sidak_p_global

`sidak_p_global(p_local, trials)`

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- Inputs: `p_local`, from 0 to 1. `trials`, number of independent trials, 1 or more.
- Result: the global p-value, from 0 to 1.

Not in this language: onoff_profile_b_batch, batch_kernel

## Release notes

- 0.1.1: first version of the R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# physstats, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events and
want to know if the count is only chance. The library gives you the probability of the
count, the strength of the evidence, and limits on the signal that your data still allows.
The Fortran module calls the C library of the same project.

[Source folder](https://github.com/ricemath/ricemath-phys-stats/tree/main/fortran)

## How to install

You need `gfortran`, [fpm](https://fpm.fortran-lang.org) and Rust (`cargo`), on Linux.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-phys-stats
cd ricemath-phys-stats
cargo build --release -p ricemath-phys-stats-capi
```

2. In the `fpm.toml` of your program, add the module:

```toml
[dependencies]
ricemath_physstats = { path = "../ricemath-phys-stats/fortran" }
```

3. Tell fpm where the C library is when you run your program:

```sh
LIB="$PWD/../ricemath-phys-stats/target/release"
fpm run --link-flag "-L$LIB -Wl,-rpath,$LIB"
```

## A complete example

```fortran
program example
  use ricemath_physstats
  implicit none
  real(c_double) :: z
  integer(c_int32_t) :: code
  type(physstats_detail) :: detail

  ! 10 expected signal events on 100 expected background events.
  code = physstats_asimov_discovery_z(10.0_c_double, 100.0_c_double, z, detail)
  if (code /= PHYSSTATS_OK) error stop 'asimov_discovery_z failed'
  print '(a, f8.6)', 'z = ', z

  ! A negative background is rejected: a status comes back and the program goes on.
  code = physstats_asimov_discovery_z(10.0_c_double, -1.0_c_double, z, detail)
  print '(a)', physstats_error_kind_name(code) // ' ' // physstats_text(detail%field) &
    // ': ' // physstats_text(detail%reason)
end program example
```

It prints:

<!-- expected output of fortran/example/example.f90 -->
```text
z = 0.983992
invalid_input b: must be above 0
```

To run it from the `fortran` folder:

```sh
LIB="$PWD/../target/release"
fpm run --example example --link-flag "-L$LIB -Wl,-rpath,$LIB"
```

## How to read an error

Each function returns a status code. `PHYSSTATS_OK` (zero) means success. A bad value does
not stop your program, and the output keeps the value it had before.

- `physstats_error_kind(code)` gives the kind: `PHYSSTATS_INVALID_INPUT` (a value is not
  allowed), `PHYSSTATS_NO_VALUE` (there is no result for these values),
  `PHYSSTATS_NULL_POINTER`, `PHYSSTATS_PANIC` or `PHYSSTATS_UNKNOWN_ERROR`.
- `physstats_error_kind_name(code)` gives the kind as text.
- Pass a `type(physstats_detail)` variable as the last argument to learn more.
  `physstats_text(detail%field)` names the bad argument and
  `physstats_text(detail%reason)` says why.

## Types

Each function has two forms under one name: all reals `real(c_double)`, or all reals
`real(c_float)`. Counts are `integer(c_int32_t)`, usually the default integer. A negative
count is rejected. The `detail` argument is optional. `physstats_version()` gives the
version of the C library.

## Functions

### asimov_discovery_z

`code = physstats_asimov_discovery_z(s, b, out, detail)`

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

`out` is one value.

### asimov_discovery_z_unc

`code = physstats_asimov_discovery_z_unc(s, b, sigma_b, out, detail)`

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.
- `sigma_b`: the uncertainty of the background count. No unit. A finite number, 0 or more.

**Result:** The expected discovery significance, in standard deviations.

`out` is one value.

### asimov_exclusion_z

`code = physstats_asimov_exclusion_z(s, b, out, detail)`

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

`out` is one value.

### normal_sf

`code = physstats_normal_sf(z, out, detail)`

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

`out` is one value.

### normal_cdf

`code = physstats_normal_cdf(z, out, detail)`

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

`out` is one value.

### z_from_p

`code = physstats_z_from_p(p, out, detail)`

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

`out` is one value.

### p_value_from_q

`code = physstats_p_value_from_q(q, out, detail)`

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

`out` has 2 elements.

### p_value_q_tilde

`code = physstats_p_value_q_tilde(q, mu_over_sigma, out, detail)`

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

`out` has 2 elements.

### cls_from_q

`code = physstats_cls_from_q(q, q_asimov, out, detail)`

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

`out` is one value.

### expected_cls_limit

`code = physstats_expected_cls_limit(sigma, cl, n_sigma, out, detail)`

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

`out` is one value.

### gross_vitells_p_global

`code = physstats_gross_vitells_p_global(q, n_ref, q_ref, out, detail)`

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

`out` is one value.

### trials_factor

`code = physstats_trials_factor(q, n_ref, q_ref, out, detail)`

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

`out` is one value.

### sidak_p_global

`code = physstats_sidak_p_global(p_local, trials, out, detail)`

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

`out` is one value.

### li_ma_z

`code = physstats_li_ma_z(n_on, n_off, alpha, out, detail)`

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

`out` is one value.

### onoff_profile_b

`code = physstats_onoff_profile_b(n_on, n_off, tau, s, out, detail)`

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the fixed signal count. No unit. A finite number, 0 or more.

**Result:** The fitted background in the signal region, as an expected count.

`out` is one value.

### onoff_q

`code = physstats_onoff_q(n_on, n_off, tau, s, out, detail)`

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the signal count to test. No unit. A finite number, 0 or more.

**Result:** The test statistic `q`, 0 or more.

`out` is one value.

### poisson_pmf

`code = physstats_poisson_pmf(n, mu, out, detail)`

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

`out` is one value.

### poisson_cdf

`code = physstats_poisson_cdf(n, mu, out, detail)`

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

`out` is one value.

### poisson_sf

`code = physstats_poisson_sf(n, mu, out, detail)`

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

`out` is one value.

### cls_values

`code = physstats_cls_values(n, s, b, out, detail)`

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- The sum `s + b` must also be at most 10,000,000.

**Result:** Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

`out` has 3 elements.

### cls_upper_limit

`code = physstats_cls_upper_limit(n, b, cl, out, detail)`

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the signal, as an expected count.

`out` is one value.

### cls_expected_limits

`code = physstats_cls_expected_limits(b, cl, out, detail)`

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

`out` has 5 elements.

### discovery_p_value

`code = physstats_discovery_p_value(n, b, out, detail)`

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

`out` has 2 elements.

### lr_discovery_z

`code = physstats_lr_discovery_z(n, b, out, detail)`

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

`out` is one value.

### discovery_count

`code = physstats_discovery_count(b, z, out, detail)`

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

`out` is one value. It is an integer.

### fc_acceptance

`code = physstats_fc_acceptance(mu, b, cl, out, detail)`

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

**Inputs:**
- `mu`: the signal mean you test. An expected count (no unit). A finite number from 0 to 10,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of whole counts. Counts between them are accepted.

`out` has 2 elements. It is an integer.

### fc_interval

`code = physstats_fc_interval(n, b, cl, step, mu_max, out, detail)`

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `step`: the spacing of the signal values to try. A finite number above 0.
- `mu_max`: the largest signal value to try. A finite number, 0 or more. `mu_max / step` must be at most 1,000,000.

**Result:** A pair `[low, high]` of signal values on the grid.

`out` has 2 elements.

### upper_limit

`code = physstats_upper_limit(n, cl, out, detail)`

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

`out` is one value.

### lower_limit

`code = physstats_lower_limit(n, cl, out, detail)`

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

`out` is one value.

### central_interval

`code = physstats_central_interval(n, cl, out, detail)`

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

`out` has 2 elements.

### beta_cdf

`code = physstats_beta_cdf(x, a, b, out, detail)`

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:**
- `x`: a number from 0 to 1.
- `a`: the first shape, finite, above 0, at most 2,000,000.
- `b`: the second shape, finite, above 0, at most 2,000,000.

**Result:** The regularized incomplete beta function, a number from 0 to 1. No unit.

`out` is one value.

### beta_quantile

`code = physstats_beta_quantile(p, a, b, out, detail)`

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:**
- `p`: a probability, above 0 and below 1.
- `a`: the first shape, above 0, at most 2,000,000.
- `b`: the second shape, above 0, at most 2,000,000.

**Result:** The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.

`out` is one value.

### fraction_interval_bayes

`code = physstats_fraction_interval_bayes(k, n, cl, prior_a, prior_b, out, detail)`

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. 1 and 1 is the uniform prior; 0.5 and 0.5 is the Jeffreys prior.

**Result:** `[low, high]`, two numbers from 0 to 1.

`out` has 2 elements.

### fraction_median_bayes

`code = physstats_fraction_median_bayes(k, n, prior_a, prior_b, out, detail)`

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. There is no default.

**Result:** The median, a number from 0 to 1.

`out` is one value.

### fraction_interval_exact

`code = physstats_fraction_interval_exact(k, n, cl, out, detail)`

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1. `low` is 0 for `k = 0` and `high` is 1 for `k = n`.

`out` has 2 elements.

### fraction_interval_wilson

`code = physstats_fraction_interval_wilson(k, n, cl, out, detail)`

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1.

`out` has 2 elements.

### cash

`code = physstats_cash(counts, model, len, out, detail)`

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** `C = 2 sum (m - n ln m)`, no unit.

`out` is one value.

### cstat

`code = physstats_cstat(counts, model, len, out, detail)`

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** A number, 0 or more.

`out` is one value.

### cstat_expected

`code = physstats_cstat_expected(model, len, out, detail)`

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:**
- `model`: the expected counts. A slice, at least 1, each above 0 and at most 900,000. The values are taken as known, not fitted.

**Result:** `[mean, variance]`, two numbers.

`out` has 2 elements.

### wstat

`code = physstats_wstat(on_counts, off_counts, model_signal, len, tau, out, detail)`

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:**
- `on_counts`: the counts in the signal region. A slice, each 0 to 1,000,000, at least 1.
- `off_counts`: the counts in the control region. Same length.
- `tau`: the control exposure divided by the signal exposure. Finite, above 0.
- `model_signal`: the expected signal per bin. Same length, each 0 or more.

**Result:** A number, 0 or more.

`out` is one value.

### onoff_p_bi

`code = physstats_onoff_p_bi(n_on, n_off, tau, out, detail)`

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the p-value in 0 to 1. For `n_on = 0` it is 1.

`out` is one value.

### onoff_z_bi

`code = physstats_onoff_z_bi(n_on, n_off, tau, out, detail)`

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 1 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the significance in standard deviations. It is negative when the p-value is above 1/2.

`out` is one value.

### fc_gauss_acceptance

`code = physstats_fc_gauss_acceptance(m, cl, out, detail)`

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

`out` has 2 elements.

### fc_gauss_interval

`code = physstats_fc_gauss_interval(x, cl, out, detail)`

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

`out` has 2 elements.

### fc_gauss_interval_sigma

`code = physstats_fc_gauss_interval_sigma(x, sigma, cl, out, detail)`

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

`out` has 2 elements.

### count_ratio_interval

`code = physstats_count_ratio_interval(a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b, out, detail)`

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Inputs:**
- `a`, `b`: the two counts. Whole numbers; `a + b` is 1 to 1,000,000. Both 0 is an error.
- `exposure_a`, `exposure_b`: the exposure of each count. Finite numbers above 0, in one unit.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `method`: `Exact`, `Wilson`, or `Bayes` with its two prior parameters.

**Result:** `(low, high)` for `(a / exposure_a) / (b / exposure_b)`. `high` is absent (`None`) when the upper limit does not exist, for example `b = 0` with `Exact` or `Wilson`.

`out` has 2 elements.

### hardness_ratio_interval

`code = physstats_hardness_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b, out, detail)`

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` above.
- `exposure_hard`, `exposure_soft`, `cl`, `method`: as above.

**Result:** `[low, high]`, two numbers from -1 to 1.

`out` has 2 elements.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_sigma_u, fc_gauss_interval_u, fraction_interval_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, fraction_median_bayes_u, onoff_p_bi_u, onoff_z_bi_u, batch_kernel, onoff_profile_b_batch

## Numbers with an uncertainty

Read the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) when an input is a measured number with a standard deviation (`std_dev`). Plain calls do not change.

## Release notes

### 0.1.0

First Fortran module: every function of the C library, in both precisions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

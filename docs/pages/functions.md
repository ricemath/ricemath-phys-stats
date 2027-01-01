# ricemath-phys-stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

## In plain words

This library helps you decide if a <abbr title="The number of events that you observed.">count</abbr> of rare <abbr title="Individual things that you count, such as flashes in a detector.">events</abbr> is real or only chance. You give it a count and the <abbr title="Events that happen without the effect you look for.">background</abbr> that you expect, and it gives you a [probability](https://en.wikipedia.org/wiki/Probability), a measure of how strong the evidence is, or a <abbr title="An upper or lower bound for the average number of events at a given confidence level.">limit</abbr>.

The measured-value type of the `_u` functions is shared by the ricemath libraries (it comes from `ricemath-core`).

**What you can do with it:**
- Turn a count into a [p-value](https://en.wikipedia.org/wiki/P-value) and a [significance](https://en.wikipedia.org/wiki/Statistical_significance): [discovery_p_value](#discovery_p_value) and [lr_discovery_z](#lr_discovery_z).
- Switch between a p-value and a number of [standard deviations](https://en.wikipedia.org/wiki/Standard_deviation): [normal_sf](#normal_sf) and [z_from_p](#z_from_p).
- Find the largest or smallest average that a count allows: [upper_limit](#upper_limit), [lower_limit](#lower_limit) and [central_interval](#central_interval).
- Plan an experiment before you take data: [asimov_discovery_z](#asimov_discovery_z) and [discovery_count](#discovery_count).
- Set a limit on a <abbr title="Events caused by the effect that you look for.">signal</abbr> over a known background: [cls_upper_limit](#cls_upper_limit) and [fc_interval](#fc_interval).
- Judge a source when you also count a background-only region: [li_ma_z](#li_ma_z) and [onoff_q](#onoff_q).
- Correct a p-value when you searched in many places: [sidak_p_global](#sidak_p_global) and [gross_vitells_p_global](#gross_vitells_p_global).
- Run many <abbr title="Paired counts from a region with a source and a region with background only.">on/off</abbr> inputs in one call: [onoff_profile_b_batch](#onoff_profile_b_batch).

**Who uses it:**
- Particle physicists decide if a bump in an event count is a new particle or a fluctuation. The [Higgs boson](https://en.wikipedia.org/wiki/Higgs_boson) was announced after a result passed five standard deviations.
- Gamma-ray astronomers count photons from a source region and from a nearby empty region. The <abbr title="A formula that compares source-region and background-region counts to measure a source significance.">Li and Ma formula</abbr> tells them how strong the source is.
- Experiment planners ask how many events they need for a discovery, and how strong a limit they can expect, before they build the detector.
- Analysts in any field that counts rare events (for example decays in a counter) report a count with an honest range or limit.

**Main topics:**
- [Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution): how a count of rare events varies around its average.
- [Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution): the bell curve. Its <abbr title="The part of a probability distribution beyond a chosen value.">tail</abbr> turns a significance into a p-value.
- [P-value](https://en.wikipedia.org/wiki/P-value) and [statistical significance](https://en.wikipedia.org/wiki/Statistical_significance): how surprising a result is, and how many standard deviations that is worth.
- [Confidence interval](https://en.wikipedia.org/wiki/Confidence_interval): a range for the true average, such as the classical limits and the <abbr title="A method that ranks counts by a likelihood ratio to build a confidence interval.">Feldman-Cousins</abbr> intervals of this library.
- [Likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test) and [profile likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Profile_likelihood): a [test statistic](https://en.wikipedia.org/wiki/Test_statistic) that compares the best fit with a fixed <abbr title="A proposed model for the counts, such as background alone.">hypothesis</abbr>. The <abbr title="A made-up data set that equals the expected values. It replaces many trial experiments.">Asimov</abbr> method and the on/off problem use it.
- [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)): a way to set a limit that does not claim too much when the data is low.
- [Look-elsewhere effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect): a chance peak is more likely when you search in many places.

**A small example.** You count 10 events over a background of 3.2:

```rust
use ricemath_phys_stats::{poisson_sf, z_from_p};
let p = poisson_sf(10, 3.2_f64).unwrap(); // about 0.001762
let z = z_from_p(p).unwrap();              // about 2.918 standard deviations
```

A background alone gives 10 events or more only about 0.18 percent of the time. That is a significance of about 2.9 standard deviations. The library does this in Rust, and in other languages through the same code.

Each plain function name, such as `normal_sf`, takes `f64`; `normal_sf(2.0_f64)` gives about `0.02275013194817921`. The `_f32` form takes `f32` and rounds one time; `normal_sf_f32(2.0_f32)` gives about `0.022750132`. The `_u` form takes measured numbers; `normal_sf_u(Measured::new(2.0_f64, 0.0).unwrap())` gives a value of about `0.02275013194817921` with standard deviation `0.0`. The `_ratio` form takes integers and exact ratios; `normal_sf_ratio((2, 1))` gives `Ok(0.02275013194817921)`. A ratio result is exact only when that function's formula is listed in the number forms table; otherwise its inputs are converted to `f64` once and it returns the plain `f64` result. An integer that `f64` cannot hold exactly, such as `9_007_199_254_740_993_i64`, is an error. The complete list is in `docs/number-forms.tsv`.

## Words to know

- **Event:** one thing that you count, such as a flash in a detector.
- **Count:** how many events you saw. It is a whole number.
- **Background:** events that happen without the effect you look for.
- **Signal:** the events of the effect you look for.
- **Mean:** the average number of events that you expect. Statisticians call it the [expected value](https://en.wikipedia.org/wiki/Expected_value).
- **[Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution):** the rule for how a count of rare events varies around its mean.
- **[Probability](https://en.wikipedia.org/wiki/Probability):** a number from 0 (never) to 1 (always).
- **[p-value](https://en.wikipedia.org/wiki/P-value):** the probability that chance alone gives a result as extreme as yours. A small p-value means a surprising result.
- **[Significance](https://en.wikipedia.org/wiki/Statistical_significance):** a p-value written as a number of standard deviations. A larger number is stronger evidence. Physicists write it as `Z`, or as "sigma".
- **[Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation):** a measure of how far values spread around the average.
- **[Gaussian](https://en.wikipedia.org/wiki/Normal_distribution):** the bell-curve shape. Its other name is the normal distribution.
- **Tail:** the part of a distribution far from the middle. The upper tail holds the large values.
- **[Survival function](https://en.wikipedia.org/wiki/Survival_function):** the probability of a value above a point, that is the upper tail. The code calls it `sf`.
- **[Distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function):** the probability of a value at or below a point, that is the lower tail. The code calls it `cdf`.
- **[Quantile](https://en.wikipedia.org/wiki/Quantile):** the point below which a given share of the probability lies. The median is the quantile at 0.5.
- **[Confidence level](https://en.wikipedia.org/wiki/Confidence_interval):** how sure the method is to contain the true value, such as 0.9 for 90 percent.
- **Upper limit:** a value that the true signal is below, at a given confidence level.
- **[Test statistic](https://en.wikipedia.org/wiki/Test_statistic):** one number, such as `q`, that measures how far the data is from a hypothesis.
- **[Likelihood ratio](https://en.wikipedia.org/wiki/Likelihood-ratio_test):** a comparison of how well two models fit the data.
- **[Profile likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Profile_likelihood):** a likelihood where the other unknown values are set to their best fit.
- **<abbr title="A made-up data set equal to the expected values.">Asimov data</abbr>:** a made-up data set that equals the expected values. It replaces many trial experiments.
- **[CLs](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)):** a limit method that does not claim too much when the data is low.
- **On region and off region:** the on region holds the source and the background. The off region holds the background only.
- **<abbr title="The size of a region or the length of time that you count.">Exposure</abbr>:** the size of a region or the length of time that you count. In an on/off search, `alpha` is the on exposure divided by the off exposure, and `tau` is `1 / alpha`.
- **<abbr title="A place where a curve rises through a chosen level.">Up-crossing</abbr>:** a place where a curve rises through a level. The look-elsewhere formulas count them.
- **<abbr title="A local p-value tests one chosen place; a global p-value tests a peak anywhere in the search.">Local and global p-value</abbr>:** the local p-value is for one chosen place. The global p-value is for a peak anywhere in the search.
- **[Look-elsewhere effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect):** a chance peak is more likely when you search in many places.
- **<abbr title="A lane is one set of inputs; a kernel is code that handles a chunk of lanes.">Lane and kernel</abbr>:** in a batch call, a lane is one set of inputs. A kernel is the code that handles a chunk of lanes.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** "not a number", a special value for a failed calculation.

## How the parts fit together

The functions form a few groups. Most groups feed the Gaussian tail functions at the end of the chain.

![A map of the function groups: counts and backgrounds go in on the left, p-values, significances and limits come out on the right.](../images/call-map.svg)

- **Tails and conversions.** [normal_sf](#normal_sf), [normal_cdf](#normal_cdf) and [z_from_p](#z_from_p) switch between a significance and a p-value. The Poisson functions [poisson_pmf](#poisson_pmf), [poisson_cdf](#poisson_cdf) and [poisson_sf](#poisson_sf) give the probability of a count. All other groups use these two sets.
- **After you have data, background known.** Start with [discovery_p_value](#discovery_p_value), which calls the Poisson tail and then [z_from_p](#z_from_p). Use [lr_discovery_z](#lr_discovery_z) for a smooth approximate significance.
- **After you have data, no background.** Use [upper_limit](#upper_limit), [lower_limit](#lower_limit) or [central_interval](#central_interval). With a known background, use [cls_upper_limit](#cls_upper_limit) or [fc_interval](#fc_interval) instead.
- **Before you take data.** [asimov_discovery_z](#asimov_discovery_z), [asimov_discovery_z_unc](#asimov_discovery_z_unc) and [asimov_exclusion_z](#asimov_exclusion_z) give the median significance of a planned search. [discovery_count](#discovery_count) gives the count that you must see. [cls_expected_limits](#cls_expected_limits) gives the limits that you expect.
- **CLs and Feldman-Cousins.** [cls_values](#cls_values) tests one signal value, and [cls_upper_limit](#cls_upper_limit) solves for the limit. [fc_acceptance](#fc_acceptance) gives the accepted counts for one signal value, and [fc_interval](#fc_interval) scans a grid of signal values.
- **You already have a test statistic.** [p_value_from_q](#p_value_from_q) and [p_value_q_tilde](#p_value_q_tilde) give a p-value. [cls_from_q](#cls_from_q) and [expected_cls_limit](#expected_cls_limit) give CLs and the expected limit.
- **On/off counts.** [li_ma_z](#li_ma_z) gives a significance at zero signal. [onoff_profile_b](#onoff_profile_b) feeds [onoff_q](#onoff_q) for any signal value, and [onoff_profile_b_batch](#onoff_profile_b_batch) does many at once.
- **Last step: many places.** If you searched many places, correct the p-value with [sidak_p_global](#sidak_p_global) for independent trials, or with [gross_vitells_p_global](#gross_vitells_p_global) and [trials_factor](#trials_factor) for a scan of one parameter.

A usual order of calls for an observed count is: a p-value from the count, then a significance, then a look-elsewhere correction if you searched many places, and a limit if you saw no clear signal.

## Gaussian tails and significance

A Gaussian (bell curve) tail tells how rare a result is.

![A bell curve with its upper tail shaded. The shaded area is the p-value, and the distance z from the middle is the significance.](../images/normal-tail.svg)

### normal_sf

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Uncertain form:** `normal_sf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `normal_sf`. The value is the same as the plain result. **Limits that give a warning:** an input range of z may be infinite, never NaN; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the complementary error function, so small tails stay exact.

**More detail:** The result is `Q(z) = 1 - Phi(z)`: the area under the standard [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) curve to the right of `z`. In particle physics a one-sided p-value `p` and a significance `Z` are linked by `p = Q(Z)`. For example, `Z = 5` gives `p = 2.87e-7`, and `z = 0` gives 0.5. The code computes `0.5 * erfc(z / sqrt 2)` with the complementary [error function](https://en.wikipedia.org/wiki/Error_function), so a far tail keeps its relative accuracy. An infinite `z` is allowed: positive infinity gives 0 and negative infinity gives 1.

**How it fits:** Use [normal_cdf](#normal_cdf) for the lower tail. Use [z_from_p](#z_from_p) to go back from a p-value to a significance. [p_value_from_q](#p_value_from_q) and [gross_vitells_p_global](#gross_vitells_p_global) use this tail.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/normal.md#normal_sf) (complete).

### normal_cdf

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Uncertain form:** `normal_cdf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `normal_cdf`. The value is the same as the plain result. **Limits that give a warning:** an input range of z may be infinite, never NaN; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the error function.

**More detail:** The result is `Phi(z)`: the area under the standard [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) curve to the left of `z`. It is 0.5 at `z = 0`, and `normal_cdf(-1)` is about 0.1587. The code computes `0.5 * erfc(-z / sqrt 2)` with the [error function](https://en.wikipedia.org/wiki/Error_function), so neither tail loses digits to a subtraction. For a small upper tail, call [normal_sf](#normal_sf) directly: `1 - normal_cdf(z)` loses small values. An infinite `z` gives 0 or 1.

**How it fits:** Use [normal_sf](#normal_sf) for the upper tail. Use [z_from_p](#z_from_p) to invert an upper-tail p-value. [cls_expected_limits](#cls_expected_limits) and [cls_from_q](#cls_from_q) use this function inside.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/normal.md#normal_cdf) (complete).

### z_from_p

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Uncertain form:** `z_from_p_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `z_from_p`. The value is the same as the plain result. **Limits that give a warning:** an input range of MIN_POSITIVE <= p < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

**More detail:** The result is the significance `Z` that solves `Q(Z) = p`: the number of standard deviations that gives an upper-tail probability `p`. A p-value of 0.5 gives 0, and one above 0.5 gives a negative `Z` (not an error). For example, `p = 2.8665e-7` gives `Z = 5`. The code starts at `sqrt(-2 ln p)`, which is a bound from above, and then takes steps of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) on `ln Q(z) - ln p`. Because `ln Q` is concave, the steps fall steadily to the root, and the loop stops when a step no longer lowers `z` (at most 100 steps). The input `p` must be at least the smallest normal number of the type, so use `f64` for a very small p-value.

**How it fits:** This function inverts [normal_sf](#normal_sf). [discovery_p_value](#discovery_p_value) calls it to turn a Poisson p-value into a significance. Use [poisson_sf](#poisson_sf) first when you start from a count.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/normal.md#z_from_p) (complete).

## Poisson probabilities

A Poisson distribution describes how often rare events happen when you count them.

![Bars for the Poisson probabilities of 0 to 14 events with a mean of 3.2. The bars for 10 events or more are shaded: their sum is the p-value 0.001762.](../images/poisson-tail.svg)

### poisson_pmf

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Uncertain form:** `poisson_pmf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `poisson_pmf`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; mean mu in [0,10^7]; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It works in logarithms, so large counts do not overflow.

**More detail:** The result is `P(N = n) = mu^n exp(-mu) / n!`: the chance of exactly `n` events when the average is `mu`. For `n = 3` and `mu = 2` it is `8 exp(-2) / 6`, about 0.1804. At `mu = 0` only `n = 0` has a probability, and it is 1. The code does not use the textbook form, which loses digits for large counts. It uses a saddle-point form based on [Stirling's approximation](https://en.wikipedia.org/wiki/Stirling%27s_approximation) of the factorial, and its relative error stays near the rounding of one `exp`, also for `n = 10^6`. A probability below the smallest value of the type becomes 0 (not an error).

**How it fits:** Use [poisson_cdf](#poisson_cdf) for `n` events or fewer and [poisson_sf](#poisson_sf) for `n` events or more. The other Poisson functions of this library build on the same probabilities, for example [upper_limit](#upper_limit) and [cls_values](#cls_values).

**Sources:** Loader (2000): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/poisson.md#poisson_pmf) (complete).

### poisson_cdf

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Uncertain form:** `poisson_cdf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `poisson_cdf`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; mean mu in [0,10^7]; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

**More detail:** The result is `P(N <= n)`: the chance of `n` events or fewer when the average is `mu`. The sum includes `n`. For `n = 2` and `mu = 3` it is `8.5 exp(-3)`, about 0.4232. The code adds terms outward from the largest term: the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise. At `mu = 0` it is 1.

**How it fits:** Use [poisson_pmf](#poisson_pmf) for exactly `n` events and [poisson_sf](#poisson_sf) for the upper tail. [cls_values](#cls_values) uses this lower tail to build CLs.

**Sources:** Loader (2000): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/poisson.md#poisson_cdf) (complete).

### poisson_sf

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Uncertain form:** `poisson_sf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `poisson_sf`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; mean mu in [0,10^7]; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

**More detail:** The result is `P(N >= n)`: the chance of `n` events or more when the average is `mu`. The sum includes `n`, so it is the p-value of an observed count `n`, and it is not `1 - poisson_cdf(n, mu)`. At `n = 0` it is 1. For `n = 1` and `mu = 1e-9` it is about `1e-9`, with all its digits. When `n` is above `mu`, the code sums the upper tail directly. Otherwise it subtracts the lower tail from 1.

**How it fits:** This is the p-value of a count. Use [z_from_p](#z_from_p) to turn it into a significance, or call [discovery_p_value](#discovery_p_value), which does both. Use [poisson_cdf](#poisson_cdf) for `n` events or fewer.

**Sources:** Loader (2000): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/poisson.md#poisson_sf) (complete).

## Classical Poisson limits

These functions turn a count into a range for the true average. They use the classical (Garwood) method.

### upper_limit

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `upper_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `upper_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0 < cl < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

**More detail:** The result is the largest average `mu` that the count still allows: the value where the chance of `n` events or fewer falls to `1 - cl`. For `n = 0` and `cl = 0.9` it is `ln 10`, about 2.303. This is the classical (Neyman) limit in the form of Garwood. It equals half of a [chi-squared](https://en.wikipedia.org/wiki/Chi-squared_distribution) quantile with `2n + 2` degrees of freedom. The code finds the root by doubling the upper end of a bracket and then halving the bracket. There is no background in this model, so do not subtract one from `n`.

**How it fits:** Use [lower_limit](#lower_limit) for a floor and [central_interval](#central_interval) for both ends. With a known background, use [cls_upper_limit](#cls_upper_limit) or [fc_interval](#fc_interval) instead.

**Sources:** Garwood (1936): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/limits.md#upper_limit) (complete).

### lower_limit

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `lower_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `lower_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0 < cl < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

**More detail:** The result is the smallest average `mu` that the count still allows: the value where the chance of `n` events or more falls to `1 - cl`. For `n = 1` and `cl = 0.9` it is `-ln 0.9`, about 0.1054. For `n = 0` the lower limit is 0. This is the classical lower limit of the Poisson mean, with no background. Give `cl` as a fraction, not a percentage.

**How it fits:** Use [upper_limit](#upper_limit) for a ceiling and [central_interval](#central_interval) for both ends. With a known background, use [fc_interval](#fc_interval).

**Sources:** Garwood (1936): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/limits.md#lower_limit) (complete).

### central_interval

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `central_interval_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `central_interval`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0 < cl < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It puts half of the missing probability in each tail.

**More detail:** The result `[low, high]` is the central [confidence interval](https://en.wikipedia.org/wiki/Confidence_interval) of the Poisson mean. It puts `(1 - cl) / 2` of the probability in each tail, so the two ends are not the one-sided limits at the same `cl`. For `n = 0` and `cl = 0.9` it is `[0, ln 20]`, with `ln 20` about 2.996. The two ends come from the same root search as [upper_limit](#upper_limit) and [lower_limit](#lower_limit), run at the smaller tail probability. There is no background in this model.

**How it fits:** Use [upper_limit](#upper_limit) or [lower_limit](#lower_limit) when you need only one side. With a known background, use [fc_interval](#fc_interval).

**Sources:** Garwood (1936): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/limits.md#central_interval) (complete).

## Asimov significance

The Asimov method gives the expected significance of a search without running many trial experiments.

### asimov_discovery_z

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Uncertain form:** `asimov_discovery_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `asimov_discovery_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite s>=0, b>0; finite s/b and output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the Asimov data set in the profile likelihood ratio.

**More detail:** The result is the median significance that a search gives when the signal `s` is really there over a known background `b`. The formula is `Z0 = sqrt(2 b h(s / b))` with `h(x) = (1 + x) ln(1 + x) - x`. It comes from the [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test) evaluated on the Asimov data set, so no trial experiments are needed. For `s = 1` and `b = 1` it is about 0.879, and for `s = 0` it is 0. The code uses a series for `h` when `s / b` is small, so the result keeps its digits.

**How it fits:** Use [asimov_discovery_z_unc](#asimov_discovery_z_unc) when the background is uncertain. Use [asimov_exclusion_z](#asimov_exclusion_z) to plan a limit. After you have data, use [discovery_p_value](#discovery_p_value).

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asimov.md#asimov_discovery_z) (complete).

### asimov_discovery_z_unc

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.
- `sigma_b`: the uncertainty of the background count. No unit. A finite number, 0 or more.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `asimov_discovery_z_unc_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `asimov_discovery_z_unc`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite s>=0, b>0, sigma_b>=0; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

**More detail:** The background is no longer known exactly: it has an uncertainty `sigma_b`, in event counts. The code treats it as a second, side measurement and profiles the likelihood, which gives `Z0 = sqrt(2 ((s + b) ln(1 + A) - C ln(1 + B)))`. Here `D = b^2 + (s + b) sigma_b^2`, `A = s b / D`, `B = sigma_b^2 s / (b (b + sigma_b^2))` and `C = b^2 / sigma_b^2`. For `s = 5`, `b = 10` and `sigma_b = 1` the result is about 1.393. When `sigma_b` is 0, the result equals [asimov_discovery_z](#asimov_discovery_z) bit for bit. Give the uncertainty itself, not its square and not a fraction of `b`.

**How it fits:** This function extends [asimov_discovery_z](#asimov_discovery_z) to an uncertain background. Compare with [asimov_exclusion_z](#asimov_exclusion_z) for planning a limit.

**Sources:** Cowan et al. (2011): no locator yet; not read; Cowan (2012): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asimov.md#asimov_discovery_z_unc) (complete).

### asimov_exclusion_z

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Uncertain form:** `asimov_exclusion_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `asimov_exclusion_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite s>=0, b>0; finite s/b and output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the Asimov data set in the profile likelihood ratio.

**More detail:** The result is the median significance with which the experiment would rule out the signal `s`, when only the background `b` is present. The formula is `Z1 = sqrt(-2 b g(s / b))` with `g(x) = ln(1 + x) - x`. It uses the Asimov data set, which is the data set that equals the expected counts, in place of many trial experiments. For `s = 0` the result is 0, and for `s = 0.5` and `b = 1` it is about 0.435. A larger value means that the experiment excludes `s` more strongly.

**How it fits:** Use [asimov_discovery_z](#asimov_discovery_z) to plan a discovery instead. For the expected limit as a signal size, use [cls_expected_limits](#cls_expected_limits).

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asimov.md#asimov_exclusion_z) (complete).

## Observed count significance

These functions judge a count that you really saw against a known background.

### discovery_p_value

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Uncertain form:** `discovery_p_value_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `discovery_p_value`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer 1<=n<=10^6; 0<b<=10^7; MIN_POSITIVE<=p<1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

**More detail:** The p-value is `P(N >= n; b)`: the exact Poisson upper tail for the background `b`. The significance is `Z = Phi^-1(1 - p)`, the number of standard deviations with the same one-sided tail. For 10 events over a background of 3.2, the p-value is about 0.001762 and the significance is about 2.918. A count of 0 is not accepted here, so use [poisson_sf](#poisson_sf) for that tail. With `f32`, a tail below the smallest normal number gives `Error::NoValue` and not a significance; use `f64` for such tails.

**How it fits:** This function calls [poisson_sf](#poisson_sf) and [z_from_p](#z_from_p) for you. Use [lr_discovery_z](#lr_discovery_z) for a smooth likelihood-ratio significance, and [discovery_count](#discovery_count) to plan how many events you need.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/counting.md#discovery_p_value) (complete).

### lr_discovery_z

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `lr_discovery_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `lr_discovery_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0<b<=10^7; finite excess ratio and output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the signed square root of the likelihood ratio test statistic.

**More detail:** The result is the signed square root of the likelihood-ratio statistic `q0 = 2 (n ln(n / b) - n + b)`. It is positive for an excess (`n` above `b`), 0 when `n = b`, and negative for a deficit. For `n = 0` it is `-sqrt(2 b)`: for `b = 2` that is -2. It changes smoothly with `n`, but it is an approximation of the exact Poisson tail. For a small count, [discovery_p_value](#discovery_p_value) is the exact answer. The [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test) compares the best fit with the background-only model.

**How it fits:** Use [discovery_p_value](#discovery_p_value) for the exact Poisson tail. The expected value of this statistic for a planned signal is [asimov_discovery_z](#asimov_discovery_z).

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/counting.md#lr_discovery_z) (complete).

### discovery_count

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Uncertain form:** `discovery_count` takes plain numbers only. It has no uncertain form.

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

**More detail:** The result is the smallest whole count `n` of at least 1 with `P(N >= n; b) <= Q(z)`, where `Q(z)` is the upper tail of the [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution). For a background of 1 and a significance of 5, the answer is 10. The code finds it by doubling a bound and then halving the bracket, with whole numbers only. The function fails with `NoValue` when the count would pass 1,000,000.

**How it fits:** This is the planning counterpart of [discovery_p_value](#discovery_p_value): that function judges a count, and this one tells you the count you need. For a planned signal size, see [asimov_discovery_z](#asimov_discovery_z).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/counting.md#discovery_count) (complete).

## CLs method and expected bands

CLs is a method to set a limit on a signal that does not claim too much when the data is low.

### cls_values

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- The sum `s + b` must also be at most 10,000,000.

**Result:** Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `CLb` is too small for the type (`Error::NoValue`).

**Uncertain form:** `cls_values_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_values`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; s,b>=0; s+b<=10^7; CDF(n,b)>=MIN_POSITIVE; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It takes Poisson lower-tail sums and divides them.

**More detail:** The three results are `CLs+b = P(N <= n; s + b)`, `CLb = P(N <= n; b)` and `CLs = CLs+b / CLb`. They are lower-tail probabilities of a [Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution), and the ratio `CLs` is the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)). Dividing by `CLb` keeps you from excluding a signal only because the data fluctuated low. A small `CLs` means that the data does not fit the signal `s`. With zero signal, `CLs` is 1. The output order is `[CLs+b, CLb, CLs]`.

**How it fits:** Use [cls_upper_limit](#cls_upper_limit) to solve for the signal that gives a chosen `CLs`. [discovery_p_value](#discovery_p_value) uses the upper tail and is for discovery, not exclusion.

**Sources:** Read (2002): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cls.md#cls_values) (complete).

### cls_upper_limit

**Ada:** `Counting.Cls_Upper_Limit` for plain inputs; `Uncertain.Cls_Upper_Limit` for measured inputs, with optional correlation and gradients. See the [Ada CLs guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/ada/README.md).

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the signal, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the search for the root fails (`Error::NoValue`).

**Uncertain form:** `cls_upper_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_upper_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; CDF(n,b)>=MIN_POSITIVE; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

**More detail:** The result is the signal `s_up` that solves `CLs(s_up) = 1 - cl`, that is `P(N <= n; s_up + b) / P(N <= n; b) = 1 - cl`. It is the upper limit of the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)) for a count `n` over a known background `b`. For `n = 0`, `b = 2` and `cl = 0.5` it is `ln 2`. The code finds the root with a bracketing search that doubles the upper end and then halves the bracket. Give `cl` as a fraction, not a percentage and not `1 - cl`.

**How it fits:** Use [cls_values](#cls_values) to test one signal value. Use [cls_expected_limits](#cls_expected_limits) to see the limits that you expect with no signal. With no background in the model, [upper_limit](#upper_limit) is the classical choice.

**Sources:** Read (2002): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cls.md#cls_upper_limit) (complete).

### cls_expected_limits

**Ada:** `Counting.Cls_Expected_Limits` for plain inputs; `Uncertain.Cls_Expected_Limits` for measured inputs, with optional correlation and gradients. See the [Ada CLs guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/ada/README.md).

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).

**Uncertain form:** `cls_expected_limits_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_expected_limits`. The value is the same as the plain result. **Limits that give a warning:** an input range of 0<b<=10^7; 0<cl<1; quantile counts <=10^6; valid component limits; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

**More detail:** The five results are the limits that [cls_upper_limit](#cls_upper_limit) gives at five background-only counts. Those counts are the quantiles of the background-only Poisson distribution at the normal probabilities `Phi(-2)`, `Phi(-1)`, 0.5, `Phi(1)` and `Phi(2)`. So the five numbers run from the minus-two-sigma band to the plus-two-sigma band, and the median is third. Counts are whole numbers, so neighbouring limits can be equal. For `b = 0.001` and `cl = 0.5`, all five are `ln 2`. This is the usual "expected band" of a limit plot, from the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)).

**How it fits:** Use [cls_upper_limit](#cls_upper_limit) when you have a real count. For the same bands from the large-sample formulas, use [expected_cls_limit](#expected_cls_limit).

**Sources:** Read (2002): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cls.md#cls_expected_limits) (complete).

## Feldman-Cousins Poisson intervals

The Feldman-Cousins method builds a range for a signal that is never empty and never goes below zero.

### fc_acceptance

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

**Inputs:**
- `mu`: the signal mean you test. An expected count (no unit). A finite number from 0 to 10,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of whole counts. Counts between them are accepted.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`). The sum `mu + b` must also be at most 10,000,000.

**Uncertain form:** `fc_acceptance` takes plain numbers only. It has no uncertain form.

**Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

**More detail:** For a true signal `mu` and a background `b`, the function picks the counts that you would accept. It ranks each count `n` by `R(n) = P(n; mu + b) / P(n; max(n, b))`, which is the ratio that Feldman and Cousins use. It starts at the best-ranked count and adds the neighbour with the higher rank until the probability reaches `cl`. A tie takes the lower count. For `mu = 4`, `b = 0` and `cl = 0.9` the interval is `[1, 8]`. The ends are counts, not limits on the signal; with `f32` a tie can move an end by one count.

**How it fits:** [fc_interval](#fc_interval) calls this function for each signal value of a grid. Compare with [central_interval](#central_interval), which has no background.

**Sources:** Feldman and Cousins (1998): Section IV, Eq. (4.1), p. 8; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_poisson.md#fc_acceptance) (complete).

### fc_interval

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `step`: the spacing of the signal values to try. A finite number above 0.
- `mu_max`: the largest signal value to try. A finite number, 0 or more. `mu_max / step` must be at most 1,000,000.

**Result:** A pair `[low, high]` of signal values on the grid.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `fc_interval_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `fc_interval`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; step>0; mu_max>=0; mu_max/step<=10^6; each grid mu+b<=10^7; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

**More detail:** The result is the first and the last grid value `k * step` whose acceptance interval holds your count `n`. This is the <abbr title="A method that ranks counts by a likelihood ratio to build a confidence interval.">Feldman-Cousins</abbr> confidence interval for a signal over a known background. It is never empty and never negative. For `n = 0`, `b = 0`, `cl = 0.9`, `step = 0.01` and `mu_max = 10.005`, the upper end is 2.43, which is the 243rd step. The answer is a grid value, so it is only as fine as `step`: choose a small step. Choose `mu_max` above the interval, or the function gives `NoValue`.

**How it fits:** This function calls [fc_acceptance](#fc_acceptance) at each grid value. The CLs choice for the same task is [cls_upper_limit](#cls_upper_limit). With no background, use [central_interval](#central_interval).

**Sources:** Feldman and Cousins (1998): Section IV, Eq. (4.1), p. 8; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_poisson.md#fc_interval) (complete).

## Asymptotic profile likelihood

These functions use the large-sample (asymptotic) formulas, so they need only a test statistic and no trial experiments.

### p_value_from_q

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `p_value_from_q_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `p_value_from_q`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q>=0; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

**More detail:** In the large-sample limit, the test statistic `q` for one parameter follows a half chi-squared law (see [Wilks' theorem](https://en.wikipedia.org/wiki/Wilks%27_theorem)). So the significance is `z = sqrt(q)` and the p-value is `p = 1 - Phi(z)`. For `q = 0` it gives `p = 0.5` and `z = 0`. A p-value that is too small for the type becomes 0 (not an error).

**How it fits:** Take `q` from your fit program, or from [onoff_q](#onoff_q) for an on/off problem. For a limit with a boundary at zero signal use [p_value_q_tilde](#p_value_q_tilde). The Gaussian tail is [normal_sf](#normal_sf).

**Sources:** Cowan et al. (2011): Eqs. (52), (53), p. 15; Eqs. (59), (60), p. 16; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#p_value_from_q) (complete).

### p_value_q_tilde

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `p_value_q_tilde_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `p_value_q_tilde`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q>=0, m=mu_over_sigma>0; finite z; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the asymptotic formula with a boundary at zero signal.

**More detail:** The statistic `q~` is for a limit when the signal cannot be negative. With `m = mu_over_sigma`, the significance is `z = sqrt(q)` when `q <= m^2`, and `z = (q + m^2) / (2 m)` above that. The p-value is `p = 1 - Phi(z)`. For `q = 3` and `m = 1`, `z = 2`. The boundary at zero changes the shape of the distribution of the statistic, which is why the formula has two parts. It follows from the large-sample [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).

**How it fits:** Use [p_value_from_q](#p_value_from_q) when there is no boundary. For CLs from these statistics, use [cls_from_q](#cls_from_q).

**Sources:** Cowan et al. (2011): Eqs. (66), (67), (68), p. 17; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#p_value_q_tilde) (complete).

### cls_from_q

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `cls_from_q_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_from_q`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q,q_asimov>=0; Phi(sqrt(q_asimov)-sqrt(q))>=MIN_POSITIVE; finite ratio; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

**More detail:** The result is `CLs = (1 - Phi(sqrt q)) / Phi(sqrt q_asimov - sqrt q)`: the upper tail for your data divided by the background-only part. The statistic `q_asimov` comes from the Asimov data set, which is the data set that equals the expected counts, so no trial experiments are needed. For `q = 0` and `q_asimov = 0` the result is 1. The function gives `NoValue` when the denominator is below the smallest normal number of the type. It uses the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)) in its large-sample form.

**How it fits:** This is the large-sample counterpart of [cls_values](#cls_values), which works from counts. Use [expected_cls_limit](#expected_cls_limit) for the limit that you expect.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#cls_from_q) (complete).

### expected_cls_limit

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).

**Uncertain form:** `expected_cls_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `expected_cls_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite sigma>0, 0<cl<1, finite n_sigma; MIN_POSITIVE<=(1-cl)*Phi(n_sigma)<1; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

**More detail:** The result is `sigma * (Phi^-1(1 - (1 - cl) * Phi(n_sigma)) + n_sigma)`. Here `sigma` is the spread of the signal estimate and `n_sigma` is the band: 0 for the median, and for example 1 or -1 for the one-sigma bands. For `sigma = 1`, `cl = 0.5` and `n_sigma = 0`, the result equals `z_from_p(0.25)`. The result has the unit of `sigma`. It is a closed formula, so it needs no root search.

**How it fits:** This is the large-sample counterpart of [cls_expected_limits](#cls_expected_limits), which works from counts. For the observed ratio, use [cls_from_q](#cls_from_q). The inverse normal tail is [z_from_p](#z_from_p).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#expected_cls_limit) (complete).

## On/off profile likelihood

An on/off search counts events in a signal region (on) and in a background-only region (off).

### li_ma_z

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `li_ma_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `li_ma_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n_on,n_off in [0,10^6]; finite alpha>0; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the signed square root of the likelihood ratio (equation 17 of Li and Ma).

**More detail:** The result is the signed significance of Li and Ma for an on/off measurement. You count `n_on` events in a region that holds the source and `n_off` events in a region of background only. The parameter `alpha` is the ratio of the on exposure to the off exposure, so the expected background in the on region is `alpha` times the off count. The result is the signed square root of a [likelihood-ratio](https://en.wikipedia.org/wiki/Likelihood-ratio_test) statistic. It is negative for a deficit, and 0 when both counts are 0. It was made for [gamma-ray astronomy](https://en.wikipedia.org/wiki/Gamma-ray_astronomy), and the formula keeps its digits for large counts.

**How it fits:** To test a chosen signal size instead of zero, use [onoff_q](#onoff_q), which needs `tau = 1 / alpha`. The fitted background comes from [onoff_profile_b](#onoff_profile_b).

**Sources:** Li and Ma (1983): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#li_ma_z) (complete).

### onoff_profile_b

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the fixed signal count. No unit. A finite number, 0 or more.

**Result:** The fitted background in the signal region, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Uncertain form:** `onoff_profile_b_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `onoff_profile_b`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n_on,n_off in [0,10^6]; finite tau>0, s>=0; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It solves a quadratic equation in closed form.

**More detail:** The model is `n_on ~ Poisson(s + b)` and `n_off ~ Poisson(tau b)`. For a fixed signal `s`, the best background `b` is the non-negative root of `(1 + tau) b^2 + ((1 + tau) s - N) b - n_off s = 0`, with `N = n_on + n_off`. The code uses the stable branch of the [quadratic formula](https://en.wikipedia.org/wiki/Quadratic_formula), so neither branch loses digits to a subtraction. For `n_on = 10`, `n_off = 20`, `tau = 2` and `s = 0` the result is 10, which is `n_off / tau`. Do not pass `alpha` from [li_ma_z](#li_ma_z) here: `tau = 1 / alpha`. This step is the "profile" of a [profile likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Profile_likelihood).

**How it fits:** [onoff_q](#onoff_q) calls this function. For many inputs at once, use [onoff_profile_b_batch](#onoff_profile_b_batch).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_profile_b) (complete).

### onoff_q

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the signal count to test. No unit. A finite number, 0 or more.

**Result:** The test statistic `q`, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Uncertain form:** `onoff_q_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `onoff_q`. The value is the same as the plain result. **Limits that give a warning:** an input range of same limits as onoff_profile_b; positive expected counts for nonzero observed counts; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It compares the likelihood at the fitted background with the best fit.

**More detail:** The result is the profile likelihood-ratio statistic `q(s) = 2 (e_on h(n_on / e_on - 1) + e_off h(n_off / e_off - 1))`, with `h(x) = (1 + x) ln(1 + x) - x`. Here `e_on = s + b` and `e_off = tau b`, and `b` is the fitted background of [onoff_profile_b](#onoff_profile_b). The statistic is 0 at the best-fit signal: for `n_on = 40`, `n_off = 100` and `tau = 4`, the value at `s = 15` is 0. The statistic is never negative, and it has no sign. A larger value means that the data fits `s` worse. It is the [profile likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Profile_likelihood) form of the [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).

**How it fits:** This function calls [onoff_profile_b](#onoff_profile_b). Turn the result into a p-value with [p_value_from_q](#p_value_from_q). At zero signal, [li_ma_z](#li_ma_z) gives the signed root.

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_q) (complete).

### fc_gauss_acceptance

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

**It fails when:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).

**Example:**

```rust
use ricemath_phys_stats::fc_gauss_acceptance;
let r = fc_gauss_acceptance(10.0_f64, 0.9)?;
```

It gives `[8.355146373048527, 11.644853626951473]`. Far from the boundary the range is symmetric around `m`: `m` minus and plus 1.6449 at `cl = 0.9`.

**Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

**How it fits:** Use [fc_gauss_interval](#fc_gauss_interval), which inverts these ranges, to get the interval of the mean. [fc_acceptance](#fc_acceptance) is the Poisson counterpart.

**Sources:** Feldman and Cousins (1998): Eqs. (4.2), (4.3), p. 9; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_gauss.md#fc_gauss_acceptance) (complete).

### fc_gauss_interval

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

**It fails when:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).

**Example:**

```rust
use ricemath_phys_stats::fc_gauss_interval;
let r = fc_gauss_interval(1.0_f64, 0.9)?;
```

It gives `[0.0, 2.6448536269514724]`. For `x = 1` and `cl = 0.9` the lower end is 0: the data do not exclude a zero mean.

**Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

**How it fits:** [fc_gauss_acceptance](#fc_gauss_acceptance) gives the ranges that this function inverts. For a value with a standard deviation other than 1 use [fc_gauss_interval_sigma](#fc_gauss_interval_sigma). [fc_interval](#fc_interval) is the Poisson form.

**Sources:** Feldman and Cousins (1998): Eqs. (4.2), (4.3), p. 9; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_gauss.md#fc_gauss_interval) (complete).

### fc_gauss_interval_sigma

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).

**Example:**

```rust
use ricemath_phys_stats::fc_gauss_interval_sigma;
let r = fc_gauss_interval_sigma(2.0_f64, 2.0, 0.9)?;
```

It gives `[0.0, 5.289707253902945]`. The result is `sigma` times the interval of `x / sigma`.

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

**How it fits:** This is a scaled form of [fc_gauss_interval](#fc_gauss_interval).

**Sources:** Feldman and Cousins (1998): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_gauss.md#fc_gauss_interval_sigma) (complete).

### onoff_p_bi

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the p-value in 0 to 1. For `n_on = 0` it is 1.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or the incomplete beta function has no value (`Error::NoValue`).

**Example:**

```rust
use ricemath_phys_stats::onoff_p_bi;
let r = onoff_p_bi(10, 5, 2.0_f64)?;
```

It gives `0.0085`. The total count is held fixed, and the p-value is a binomial tail with `rho = 1 / (1 + tau)`.

**Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

**How it fits:** [onoff_z_bi](#onoff_z_bi) turns this p-value into a significance. [li_ma_z](#li_ma_z) is the profile-likelihood counterpart.

**Sources:** Cousins et al. (2008): Eqs. (13), (14), p. 7; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_p_bi) (complete).

### onoff_z_bi

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 1 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the significance in standard deviations. It is negative when the p-value is above 1/2.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`Error::NoValue`).

**Example:**

```rust
use ricemath_phys_stats::onoff_z_bi;
let r = onoff_z_bi(10, 5, 2.0_f64)?;
```

It gives `2.3865`. The significance comes from the smaller tail of the normal curve, so a p-value of 1e-300 still gives a correct result.

**Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

**How it fits:** This function calls [onoff_p_bi](#onoff_p_bi). Compare [li_ma_z](#li_ma_z).

**Languages for the five functions from `onoff_p_bi` to `fc_gauss_interval_sigma`:** Rust, C and the languages over it, Go (`OnoffPBi`, `OnoffZBi`, `FcGaussAcceptance`, `FcGaussInterval`, `FcGaussIntervalSigma`) and Ada (package `Z_Bi_Fc_Gauss`). The first two (`onoff_p_bi`, `onoff_z_bi`) are also in Excel XLL as `PHYSSTATS.ONOFF_P_BI` and `PHYSSTATS.ONOFF_Z_BI`; the three `fc_gauss` functions are not in Excel XLL, because the add-in does not offer them yet. WebAssembly and JavaScript (`onoffPBi`, `onoffZBi`, `fcGaussAcceptance`, `fcGaussInterval`, `fcGaussIntervalSigma`) and the Excel add-in (`PHYSSTATS.ONOFF_P_BI`, `PHYSSTATS.ONOFF_Z_BI`, `PHYSSTATS.FC_GAUSS_ACCEPTANCE`, `PHYSSTATS.FC_GAUSS_INTERVAL`, `PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA`). The Excel XLL does not have them yet: it is a separate C binding that this change did not touch. Excel XLL exposes `PHYSSTATS.FC_GAUSS_ACCEPTANCE`, `PHYSSTATS.FC_GAUSS_INTERVAL` and `PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA`; each spills two endpoint cells.

**Sources:** Cousins et al. (2008): Eqs. (13), (14), p. 7; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_z_bi) (complete).

## Look-elsewhere corrections

A search that looks in many places finds a chance peak more easily. These functions correct for that.

### gross_vitells_p_global

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Uncertain form:** `gross_vitells_p_global_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `gross_vitells_p_global`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q,n_ref,q_ref>=0; finite up-crossing term; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

**More detail:** The result is `Q(sqrt q) + n_ref exp(-(q - q_ref) / 2)`. The first term is the local p-value. The second term covers the other places in the search range where the statistic could cross the level `q`; `n_ref` is the expected number of up-crossings at the level `q_ref`. With `n_ref = 0` the bound is the local p-value: for `q = 1` it is 0.1587. The value is not cut at 1. This is the correction for the [look-elsewhere effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect) by Gross and Vitells, for one parameter.

**How it fits:** [trials_factor](#trials_factor) divides this bound by the local p-value. For a known number of independent trials, use [sidak_p_global](#sidak_p_global). Take `q` from a fit, or from [onoff_q](#onoff_q).

**Sources:** Gross and Vitells (2010): Eq. (5), p. 3; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/lee.md#gross_vitells_p_global) (complete).

### trials_factor

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the local p-value is too small for the type (`Error::NoValue`).

**Uncertain form:** `trials_factor_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `trials_factor`. The value is the same as the plain result. **Limits that give a warning:** an input range of same as gross_vitells_p_global; Q(sqrt(q))>=MIN_POSITIVE; finite ratio; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It divides `gross_vitells_p_global` by the local p-value.

**More detail:** The result is `p_global / p_local`, with `p_global` from [gross_vitells_p_global](#gross_vitells_p_global). It tells you how much the search range inflates the p-value. It is 1 when `n_ref = 0`, and it is at least 1 for valid inputs. If the local p-value is below the smallest normal number of the type, the function gives `NoValue`: use `f64` then. The ratio is not a count of independent trials.

**How it fits:** This function calls [gross_vitells_p_global](#gross_vitells_p_global). For independent trials, [sidak_p_global](#sidak_p_global) is the direct choice. See the [look-elsewhere effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect).

**Sources:** Gross and Vitells (2010): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/lee.md#trials_factor) (complete).

### sidak_p_global

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `sidak_p_global_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `sidak_p_global`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite p_local in [0,1]; finite trials>=1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

**More detail:** The result is `1 - (1 - p_local)^trials`: the chance that at least one of `trials` independent tests gives a p-value as small as `p_local`. For `p_local = 1e-12` and 100 trials, the result is about `1e-10`. The code computes it as `-expm1(trials * ln(1 - p_local))`, so a small result keeps its digits. This is the [Sidak correction](https://en.wikipedia.org/wiki/%C5%A0id%C3%A1k_correction). It is right for independent trials only, not for correlated ones. The limits `p_local = 0` and `p_local = 1` are allowed, and `trials` is a number, not a count.

**How it fits:** For a search over a continuous parameter, use [gross_vitells_p_global](#gross_vitells_p_global). Take `p_local` from [poisson_sf](#poisson_sf) or [discovery_p_value](#discovery_p_value).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/lee.md#sidak_p_global) (complete).

## Intervals for fractions and small counts

These functions give the range of a fraction `k / n` and the fit statistics of counts. Each interval is `[low, high]` with 0 <= low <= high <= 1.

**Languages for the ten functions from `beta_cdf` to `wstat`:** Rust, Go (`BetaCdf`, `Cash` and the others), Ada (package `Beta`, `Fraction` or `Cash`), MATLAB and Octave (`ricemath.physstats.beta_cdf`, `ricemath.physstats.cash` and the others), Perl, WebAssembly and JavaScript (`betaCdf`, `cash` and the others) and the Excel add-in (`PHYSSTATS.BETA_CDF`, `PHYSSTATS.CASH` and the others). The Excel add-in reads a list of bins from a range of cells. The Excel XLL does not have them: it is a separate C binding that this change did not touch.

### beta_cdf

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:**
- `x`: a number from 0 to 1.
- `a`: the first shape, finite, above 0, at most 2,000,000.
- `b`: the second shape, finite, above 0, at most 2,000,000.

**Result:** The regularized incomplete beta function, a number from 0 to 1. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the series does not converge (`Error::NoValue`).

**Method:** It sums a continued fraction and uses the mirror form `1 - I(1-x; b, a)` for large `x`.

**More detail:** `beta_cdf(0.3, 1.0, 1.0)` is 0.3, and `beta_cdf(0.5, 3.0, 1.0)` is 0.125. The prefactor uses a saddle-point form with a Stirling remainder, so large `a` and `b` keep their digits. The measured accuracy is in the expansion note.

**How it fits:** [beta_quantile](#beta_quantile) is the inverse. [fraction_interval_bayes](#fraction_interval_bayes) uses both.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/beta.md#beta_cdf) (complete).

### beta_quantile

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:**
- `p`: a probability, above 0 and below 1.
- `a`: the first shape, above 0, at most 2,000,000.
- `b`: the second shape, above 0, at most 2,000,000.

**Result:** The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is below the smallest normal number (`Error::NoValue`).

**Method:** It halves the range 0 to 1 until no float lies between the ends.

**More detail:** `beta_quantile(0.25, 1.0, 1.0)` is 0.25. Feeding the result back to [beta_cdf](#beta_cdf) returns `p` within 1e-12.

**How it fits:** This function inverts [beta_cdf](#beta_cdf). The interval functions below call it.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/beta.md#beta_quantile) (complete).

### fraction_interval_bayes

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. 1 and 1 is the uniform prior; 0.5 and 0.5 is the Jeffreys prior.

**Result:** `[low, high]`, two numbers from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile has no value (`Error::NoValue`).

**Method:** It takes the quantiles at `alpha/2` and `1 - alpha/2` of the Beta(k + prior_a, n - k + prior_b) posterior, with `alpha = 1 - cl`.

**More detail:** The interval can exclude `k / n` when `k = 0` or `k = n`. For `k = 0` the low end is above 0. This is the interval of Cameron (2011), Eq. 2 and 3, with the uniform prior.

**How it fits:** Uses [beta_quantile](#beta_quantile). [fraction_median_bayes](#fraction_median_bayes) gives the middle of the same posterior.

**Sources:** Cameron (2011): Eq. 2, 3 (uniform prior), Section 3 (Jeffreys prior); read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_interval_bayes) (complete).

### fraction_median_bayes

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. There is no default.

**Result:** The median, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the quantile has no value (`Error::NoValue`).

**Method:** It is the quantile at 1/2 of the posterior of [fraction_interval_bayes](#fraction_interval_bayes).

**More detail:** For `k = 0` it is above 0, and for `k = n` it is below 1, so it never claims a certain result.

**How it fits:** Uses [beta_quantile](#beta_quantile).

**Sources:** Cameron (2011): Eq. 2, 3 (uniform prior), Section 3 (Jeffreys prior); read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_median_bayes) (complete).

### fraction_interval_exact

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1. `low` is 0 for `k = 0` and `high` is 1 for `k = n`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile has no value (`Error::NoValue`).

**Method:** It uses the beta quantiles `beta_quantile(alpha/2, k, n-k+1)` and `beta_quantile(1 - alpha/2, k+1, n-k)`.

**More detail:** It contains the uniform-prior Bayesian interval, and its coverage is at least `cl`. The ends for `k = 0` and `k = n` are the closed forms `1 - (alpha/2)^(1/n)` and `(alpha/2)^(1/n)`.

**How it fits:** Uses [beta_quantile](#beta_quantile). Compare [fraction_interval_wilson](#fraction_interval_wilson).

**Sources:** Cameron (2011): Eq. 5 to 8 (Clopper and Pearson); read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_interval_exact) (complete).

### fraction_interval_wilson

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves `(k/n - p)^2 = z^2 p (1-p) / n` for `p`, with `z = z_from_p(alpha/2)`, and finds the second root without a subtraction.

**More detail:** `low` is exactly 0 for `k = 0` and `high` is exactly 1 for `k = n`. For `k = 0`, `high = z^2 / (n + z^2)`.

**How it fits:** Uses [z_from_p](#z_from_p). Compare [fraction_interval_exact](#fraction_interval_exact).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_interval_wilson) (complete).

### count_ratio_interval

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Inputs:**
- `a`, `b`: the two counts. Whole numbers; `a + b` is 1 to 1,000,000. Both 0 is an error.
- `exposure_a`, `exposure_b`: the exposure of each count. Finite numbers above 0, in one unit.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `method`: `Exact`, `Wilson`, or `Bayes` with its two prior parameters.

**Result:** `(low, high)` for `(a / exposure_a) / (b / exposure_b)`. `high` is absent (`None`) when the upper limit does not exist, for example `b = 0` with `Exact` or `Wilson`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** Given `a + b`, the count `a` is binomial with `p = r ea / (r ea + eb)`. It takes the limits of `p` from the fraction functions and maps them to `r = (p / (1 - p)) (eb / ea)`.

**More detail:** The background is not subtracted. For a source with background, use the on/off functions. The derivation is in `docs/expansion/count-ratio.md`.

**How it fits:** Uses [fraction_interval_exact](#fraction_interval_exact), [fraction_interval_wilson](#fraction_interval_wilson) and [fraction_interval_bayes](#fraction_interval_bayes).


**Languages:** Rust, Fortran (`physstats_count_ratio_interval`, `physstats_hardness_ratio_interval`), MATLAB (`ricemath.physstats.count_ratio_interval`, `ricemath.physstats.hardness_ratio_interval`), COBOL (`rm_physstats_count_ratio_interval`, `rm_physstats_hardness_ratio_interval`), Perl (`count_ratio_interval`, `hardness_ratio_interval`), Excel with the XLL (`COUNT_RATIO_INTERVAL`, `HARDNESS_RATIO_INTERVAL`), Go (`CountRatioInterval`, `HardnessRatioInterval`), Ada (`Count_Ratio.Count_Ratio_Interval`, `Count_Ratio.Hardness_Ratio_Interval`), JavaScript over WebAssembly (`countRatioInterval`, `hardnessRatioInterval`) and Excel with the Office add-in (`PHYSSTATS.COUNT_RATIO_INTERVAL`, `PHYSSTATS.HARDNESS_RATIO_INTERVAL`). In JavaScript the method is `'exact'`, `'wilson'` or `{ kind: 'bayes', priorA, priorB }`, and the absent upper limit is `high: null`, not a number. In Excel the method is the number 0 (exact), 1 (Wilson) or 2 (Bayes) with the two prior cells, and the absent upper limit is the cell error `#N/A`. In Fortran the absent upper limit is NaN and the status argument is `PHYSSTATS_ABSENT_LIMIT`. In MATLAB it is `NaN` and the kind `absent_limit`. In COBOL the status field is `RM-ABSENT-LIMIT` and the upper value is NaN, not a real-looking number. In Perl it is `undef` and the kind is `'absent_limit'`. In the XLL it is the cell error `#N/A`. In every language `hardness_ratio_interval` gives the upper limit 1. In Ada the absent upper limit is a result with `Has_High` False and no `High`; `Hardness_Ratio_Interval` gives the upper limit 1. In Go the absent upper limit is the value `hasHigh = false` (the result is `low, high, hasHigh, err`), and `high` is 0 then; `HardnessRatioInterval` gives the upper limit 1.

**Worked example:** 5 events above and 2 below, equal exposure, 90 % level, `Exact`: the ratio is from 0.518 to 17.7. With 5 above and 0 below the lower limit is 1.22 and there is no upper limit.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/expansion/count-ratio.md#count_ratio_interval) (complete).

### hardness_ratio_interval

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` above.
- `exposure_hard`, `exposure_soft`, `cl`, `method`: as above.

**Result:** `[low, high]`, two numbers from -1 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`. For equal exposure this is `2 p - 1` of the limits of the fraction. A missing upper limit of `r` gives the upper limit 1.

**More detail:** The background is not subtracted; for a source with background use the on/off functions.

**How it fits:** Uses [count_ratio_interval](#count_ratio_interval).


**Worked example:** 5 hard and 2 soft counts, equal exposure, 90 % level, `Exact`: the hardness ratio is from -0.317 to 0.893.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/expansion/count-ratio.md#hardness_ratio_interval) (complete).

### cash

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** `C = 2 sum (m - n ln m)`, no unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).

**Method:** It sums the Poisson log-likelihood terms that depend on the model.

**More detail:** A bin with `n = 0` adds `2 m`. The constant terms of the data are left out, so only differences of `C` have a meaning.

**How it fits:** [cstat](#cstat) adds the data terms, so that the best fit is 0.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cash.md#cash) (complete).

### cstat

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).

**Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.

**More detail:** `cstat` minus [cash](#cash) is `2 sum (n ln n - n)`. For one bin, the value is [lr_discovery_z](#lr_discovery_z) squared.

**How it fits:** [cstat_expected](#cstat_expected) gives the mean and variance of this value.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cash.md#cstat) (complete).

### cstat_expected

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:**
- `model`: the expected counts. A slice, at least 1, each above 0 and at most 900,000. The values are taken as known, not fitted.

**Result:** `[mean, variance]`, two numbers.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It sums the exact Poisson terms for counts within 12 standard deviations of each mean, plus 40.

**More detail:** The omitted probability is below 2^-80. For `m = 10000` the mean is within 0.0001 of 1 and the variance is within 0.001 of 2.

**How it fits:** Compare the result of [cstat](#cstat).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cash.md#cstat_expected) (complete).

### wstat

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:**
- `on_counts`: the counts in the signal region. A slice, each 0 to 1,000,000, at least 1.
- `off_counts`: the counts in the control region. Same length.
- `tau`: the control exposure divided by the signal exposure. Finite, above 0.
- `model_signal`: the expected signal per bin. Same length, each 0 or more.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin gives no value (`Error::NoValue`).

**Method:** It sums [onoff_q](#onoff_q) over the bins; each background is at its best value.

**More detail:** The best background can be 0 when the off count is 0. W then does not follow the chi-square law closely. For one bin with `s = 0` the value is [li_ma_z](#li_ma_z) squared.

**How it fits:** Calls [onoff_profile_b](#onoff_profile_b) through [onoff_q](#onoff_q).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cash.md#wstat) (complete).

## Exact numbers

An exact number of a formula (a fraction such as 4/405, or a constant such as pi) is kept exact in the
new functions: it is two integers and one division, rounded to `f32` or `f64` one time only. It is never
rounded decimal text. A number that a paper measured or fitted is written as the paper prints it, with a
citation. The gate checks this rule for the files that the new functions live in.

## Rust batch functions

### onoff_profile_b_batch

**In plain words:** Profiles the background for each set of on/off inputs. Each result has the same bits or error as the scalar function.

**Inputs:** Slices `n_on`, `n_off`, `tau`, and `s`, plus a mutable output slice. All slices have the same length. Each lane follows the limits of `onoff_profile_b`.

**Result:** Each output lane holds `Result<T, Error>`, for `f32` or `f64`. Empty slices are accepted. An invalid lane does not stop other lanes.

**It fails when:** a length differs from `n_on.len()`. `BatchError::LengthMismatch` gives the parameter name, expected length, and found length. All outputs stay unchanged.

**Uncertain form:** `onoff_profile_b_batch` takes plain numbers only. It has no uncertain form.

**Method:** Calls the scalar function in stack chunks of at most 64 lanes.

**More detail:** Each lane `i` holds one on/off problem: `n_on[i]`, `n_off[i]`, `tau[i]` and `s[i]`. The function runs [onoff_profile_b](#onoff_profile_b) on each lane and stores the `Result` in `out[i]`, with the same bits as the scalar call. A bad lane does not stop the others. The outer `Result` reports only a length mismatch, checked in the order `n_off`, `tau`, `s`, `out`. The work runs in chunks of at most 64 lanes on the stack, and the function does not allocate. A kernel does the work of each chunk, and [batch_kernel](#batch_kernel) names the active one.

**How it fits:** Use this function when you have many on/off inputs in slices. For one input, use [onoff_profile_b](#onoff_profile_b). Use [batch_kernel](#batch_kernel) to see the active kernel.

**Sources:** same method as `onoff_profile_b` (complete).

### batch_kernel

**In plain words:** Names the kernel used by the Rust batch functions.

**Inputs:** None.

**Result:** `batch_kernel()` returns `"scalar"` in a plain build.

**It fails when:** Never.

**Uncertain form:** `batch_kernel` takes plain numbers only. It has no uncertain form.

**Method:** Returns the name of the active batch kernel.

**More detail:** The kernel is the code that runs one chunk of lanes. A plain build returns `"scalar"`. When the `simd` feature is on, the name can also be `"avx2"` or `"neon"` ([SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) code for two kinds of processor). The kernel does not change the results: each lane has the bits of the scalar function.

**How it fits:** This function names the kernel that [onoff_profile_b_batch](#onoff_profile_b_batch) uses.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/batch.md#batch_kernel) (complete).

## Additional measured-input forms

### beta_cdf_u

**In plain words:** Returns `beta_cdf` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `beta_cdf`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `beta_cdf`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`beta_cdf_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `beta_cdf` (complete).

### beta_quantile_u

**In plain words:** Returns `beta_quantile` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `beta_quantile`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `beta_quantile`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`beta_quantile_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `beta_quantile` (complete).

### fc_gauss_acceptance_u

**In plain words:** Returns `fc_gauss_acceptance` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fc_gauss_acceptance`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fc_gauss_acceptance`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fc_gauss_acceptance_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `fc_gauss_acceptance` (complete).

### fc_gauss_interval_u

**In plain words:** Returns `fc_gauss_interval` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fc_gauss_interval`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fc_gauss_interval`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fc_gauss_interval_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `fc_gauss_interval` (complete).

### fc_gauss_interval_sigma_u

**In plain words:** Returns `fc_gauss_interval_sigma` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fc_gauss_interval_sigma`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fc_gauss_interval_sigma`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fc_gauss_interval_sigma_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `fc_gauss_interval_sigma` (complete).

### fraction_interval_bayes_u

**In plain words:** Returns `fraction_interval_bayes` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_interval_bayes`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_interval_bayes`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_interval_bayes_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `fraction_interval_bayes` (complete).

### fraction_median_bayes_u

**In plain words:** Returns `fraction_median_bayes` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_median_bayes`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_median_bayes`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_median_bayes_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `fraction_median_bayes` (complete).

### fraction_interval_exact_u

**In plain words:** Returns `fraction_interval_exact` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_interval_exact`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_interval_exact`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_interval_exact_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `fraction_interval_exact` (complete).

### fraction_interval_wilson_u

**In plain words:** Returns `fraction_interval_wilson` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_interval_wilson`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_interval_wilson`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_interval_wilson_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `fraction_interval_wilson` (complete).

### onoff_p_bi_u

**In plain words:** Returns `onoff_p_bi` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `onoff_p_bi`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `onoff_p_bi`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`onoff_p_bi_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).

**Sources:** same method as `onoff_p_bi` (complete).

### onoff_z_bi_u

**In plain words:** Returns `onoff_z_bi` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `onoff_z_bi`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `onoff_z_bi`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`onoff_z_bi_u`](https://github.com/ricemath/ricemath-phys-stats/blob/main/src/generated/uncertain_rest.rs).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** same method as `onoff_z_bi` (complete).

## Independent uncertainty forms

Precision: first-order propagation in f64, rounded to the input type. The nominal value
has exactly the plain-call bits. Confidence/prior settings in the analytic ratio forms remain fixed.

| Function | Method |
|---|---|
| `beta_cdf_u` | checked central differences |
| `beta_quantile_u` | checked central differences |
| `fc_gauss_acceptance_u` | checked central differences |
| `fc_gauss_interval_u` | checked central differences |
| `fc_gauss_interval_sigma_u` | checked central differences |
| `fraction_interval_bayes_u` | checked central differences |
| `fraction_median_bayes_u` | checked central differences |
| `fraction_interval_exact_u` | checked central differences |
| `fraction_interval_wilson_u` | checked central differences |
| `onoff_p_bi_u` | checked central differences |
| `onoff_z_bi_u` | checked central differences |
| `count_ratio_interval_u` | analytic derivatives |
| `hardness_ratio_interval_u` | analytic derivatives |
| `wstat_u` | analytic derivatives |

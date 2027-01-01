# ricemath-phys-stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

- `no_std`: the library works without `std`.
- No allocation: the library allocates nothing.
- The default build forbids unsafe code. The optional `simd` kernels use intrinsics.
- `f32` and `f64`: every function works with both float types.
- All transcendental operations use `libm`.

## Install

See [Worked examples](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/examples.md) for short Rust and Python programs based on common analysis tasks.

If the registry does not have this version, build the Ada package from the source. See the
[Ada page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md).

For Perl, install the C library and run `cpanm Math::RiceMath::PhysStats`. See the
[Perl install guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md).

```sh
cargo add ricemath-phys-stats
```

Or add this line to the `[dependencies]` of your `Cargo.toml`:

```toml
ricemath-phys-stats = "0.1"
```

Supported versions and platforms:

- Rust 1.85 or later. The crate uses edition 2024.
- The code is pure Rust. It has no system library and no build script. It builds on each target that Rust supports.
- The crate has two dependencies: `libm`, for the elementary functions, and `ricemath-core`, which supplies the shared measured-value types (`Measured`, `Uncertain`, `Fraction` and the warnings) used by the `_u` functions. All results are the same on every platform.
- The tests also build the crate for `thumbv7em-none-eabihf` (a small embedded chip) and for `wasm32-unknown-unknown` (WebAssembly), without `std`.

For `no_std`, add `default-features = false` to the dependency entry. The same public functions stay available.

Enable the optional `simd` feature for batch calls:

```toml
ricemath-phys-stats = { version = "0.1", features = ["simd"] }
```

`onoff_profile_b_batch` uses AVX2 on supported x86-64 processors and NEON on
AArch64. Other processors use the scalar kernel. The feature is off by default.
Each result has the same bits as its scalar call. The feature works without `std`.
On the measured x86-64 processor, both AVX2 kernels (`f32` and `f64`) are faster than the scalar loop.
See the [measured batch timings](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/benchmarks.md) for speed and repeat commands.

Import a function from the crate root:

```rust
use ricemath_phys_stats::{Error, discovery_p_value};
```

## Quick start

This program counts 12 events over an expected background of 4.0 events. It gets a p-value and a significance.

```rust
use ricemath_phys_stats::{Error, discovery_p_value};

fn main() -> Result<(), Error> {
    let [p, z] = discovery_p_value(12, 4.0_f64)?;
    println!("p = {p:.6}, z = {z:.3}");
    Ok(())
}
```

It prints:

```text
p = 0.000915, z = 3.116
```

The p-value is the chance that the background alone gives 12 events or more. The significance is the same result in standard deviations.

This program gives a bad input (NaN, that is, "not a number"). The function returns an error and not a wrong number.

```rust
use ricemath_phys_stats::normal_sf;

fn main() {
    match normal_sf(f64::NAN) {
        Ok(q) => println!("{q}"),
        Err(e) => println!("error: {e}"),
    }
}
```

It prints:

```text
error: invalid input z: must not be NaN
```

## Functions

The crate root exports 40 functions. Each function returns `Result<value, Error>`.
A count is a whole number of events. A mean is an expected number of events. Counts and means have no other unit.
Probabilities, confidence levels and likelihood-ratio statistics have no unit.
`Z` is a one-sided Gaussian significance in standard deviations (sigma), with `p = 1 - Phi(Z)`.
Each example is the body of a function that returns `Result<(), Error>`. A test of the crate runs each example and compares its output with the printed text.

Guides with more detail:

- [Convert Gaussian p-values and one-sided significances](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/gaussian-p-values-and-significances.md).
- [Calculate Poisson probabilities and Garwood confidence limits](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/poisson-probabilities-and-confidence-limits.md).
- [Calculate Asimov discovery and exclusion significance](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/asimov-discovery-and-exclusion-significance.md).
- [Test an observed count against a known background](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/observed-count-significance.md).
- [Calculate CLs signal limits and expected bands](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/cls-signal-limits-and-expected-bands.md).
- [Calculate Feldman-Cousins Poisson intervals](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/feldman-cousins-poisson-intervals.md).
- [Convert asymptotic profile-likelihood statistics to p-values](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/asymptotic-profile-likelihood-p-values.md).
- [Calculate Li-Ma significance and on/off profile likelihood](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/li-ma-on-off-profile-likelihood.md).
- [Correct for the look-elsewhere effect](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/look-elsewhere-global-p-values.md).

The [guide index and question map](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/index.md) helps you to choose a function.

Index of the functions:

**Gaussian tails and significance.** A Gaussian (bell curve) tail tells how rare a result is.

- [`normal_sf`](#normal_sf): Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve.
- [`normal_cdf`](#normal_cdf): Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve.
- [`z_from_p`](#z_from_p): Tells you how many standard deviations a p-value is worth.

**Poisson probabilities.** A Poisson distribution describes how often rare events happen when you count them.

- [`poisson_pmf`](#poisson_pmf): Tells you how likely it is to count exactly `n` events when you expect `mu`.
- [`poisson_cdf`](#poisson_cdf): Tells you how likely it is to count `n` events or fewer when you expect `mu`.
- [`poisson_sf`](#poisson_sf): Tells you how likely it is to count `n` events or more when you expect `mu`.

**Classical Poisson limits.** These functions turn a count into a range for the true average. They use the classical (Garwood) method.

- [`upper_limit`](#upper_limit): Tells you the largest average that still fits a count of `n` events at your confidence level.
- [`lower_limit`](#lower_limit): Tells you the smallest average that still fits a count of `n` events at your confidence level.
- [`central_interval`](#central_interval): Gives you a low and a high value for the average that fit a count of `n` events.

**Asimov significance.** The Asimov method gives the expected significance of a search without running many trial experiments.

- [`asimov_discovery_z`](#asimov_discovery_z): Tells you how strong a signal of size `s` over a background `b` will look on average.
- [`asimov_discovery_z_unc`](#asimov_discovery_z_unc): Does the same as `asimov_discovery_z`, and also counts the doubt about the background.
- [`asimov_exclusion_z`](#asimov_exclusion_z): Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`.

**Observed count significance.** These functions judge a count that you really saw against a known background.

- [`discovery_p_value`](#discovery_p_value): Tells you how likely it is that the background alone gives `n` events or more.
- [`lr_discovery_z`](#lr_discovery_z): Tells you the significance of `n` events over a background `b` by the likelihood ratio.
- [`discovery_count`](#discovery_count): Tells you the smallest count that would be a discovery at significance `z` over a background `b`.

**CLs method and expected bands.** CLs is a method to set a limit on a signal that does not claim too much when the data is low.

- [`cls_values`](#cls_values): Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`.
- [`cls_upper_limit`](#cls_upper_limit): Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`.
- [`cls_expected_limits`](#cls_expected_limits): Tells you the limits that you expect to get when only the background is present.

**Feldman-Cousins Poisson intervals.** The Feldman-Cousins method builds a range for a signal that is never empty and never goes below zero.

- [`fc_acceptance`](#fc_acceptance): Tells you which counts the method accepts when the true signal is `mu`.
- [`fc_interval`](#fc_interval): Gives you the range of signal values that fit your count `n` over a background `b`.

**Asymptotic profile likelihood.** These functions use the large-sample (asymptotic) formulas, so they need only a test statistic and no trial experiments.

- [`p_value_from_q`](#p_value_from_q): Turns a test statistic `q` into a p-value and a significance.
- [`p_value_q_tilde`](#p_value_q_tilde): Does the same for the one-sided limit statistic, which cannot go below zero signal.
- [`cls_from_q`](#cls_from_q): Gives you CLs from the test statistic of your data and the test statistic of the Asimov data.
- [`expected_cls_limit`](#expected_cls_limit): Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate.

**On/off profile likelihood.** An on/off search counts events in a signal region (on) and in a background-only region (off).

- [`li_ma_z`](#li_ma_z): Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region.
- [`onoff_profile_b`](#onoff_profile_b): Tells you the best fit for the background when the signal is fixed to `s`.
- [`onoff_q`](#onoff_q): Gives you the test statistic for a signal `s` in an on/off search.
- [`fc_gauss_acceptance`](#fc_gauss_acceptance): Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative.
- [`fc_gauss_interval`](#fc_gauss_interval): Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1.
- [`fc_gauss_interval_sigma`](#fc_gauss_interval_sigma): Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`.
- [`onoff_p_bi`](#onoff_p_bi): Gives you the binomial p-value of an on/off count.
- [`onoff_z_bi`](#onoff_z_bi): Gives you the significance of an on/off count from the binomial p-value.

**Intervals for fractions and small counts.** These functions give the range of a fraction and the fit statistics of counts.

- [`beta_cdf`](#beta_cdf): Gives you the chance that a beta-distributed number is at most `x`.
- [`beta_quantile`](#beta_quantile): Gives you the `x` where the beta chance reaches `p`.
- [`fraction_interval_bayes`](#fraction_interval_bayes): Gives you the range of a fraction from the Bayesian posterior.
- [`fraction_median_bayes`](#fraction_median_bayes): Gives you the middle value of the posterior of a fraction.
- [`fraction_interval_exact`](#fraction_interval_exact): Gives you the Clopper-Pearson range of a fraction.
- [`fraction_interval_wilson`](#fraction_interval_wilson): Gives you the Wilson score range of a fraction.
- [`count_ratio_interval`](#count_ratio_interval): Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.
- [`hardness_ratio_interval`](#hardness_ratio_interval): Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.
- [`cash`](#cash): Gives you the Cash statistic of counts against a model.
- [`cstat`](#cstat): Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit.
- [`cstat_expected`](#cstat_expected): Gives you the mean and variance of the C-statistic when the counts follow the model.
- [`wstat`](#wstat): Gives you the W statistic for on/off counts with a free background.

**Look-elsewhere corrections.** A search that looks in many places finds a chance peak more easily. These functions correct for that.

- [`gross_vitells_p_global`](#gross_vitells_p_global): Tells you the chance that a peak this high shows up anywhere in your search range.
- [`trials_factor`](#trials_factor): Tells you how many times larger the global p-value is than the local one.
- [`sidak_p_global`](#sidak_p_global): Tells you the chance that at least one of several independent trials gives a p-value this small.

### `asimov_discovery_z`

- **In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:**

  ```rust
  pub fn asimov_discovery_z<T: Float>(s: T, b: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `s` (`f64` or `f32`, unit events): the expected signal count. Limits: A finite number, 0 or more.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number above 0.

- **Result:** type `T` (`f64` or `f32`). The expected discovery significance, in standard deviations.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::asimov_discovery_z;
  let z = asimov_discovery_z(10.0_f64, 100.0)?;
  println!("{z:.4}");
  ```

  It prints:

  ```text
  0.9840
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `asimov_discovery_z_unc`

- **In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:**

  ```rust
  pub fn asimov_discovery_z_unc<T: Float>(
      s: T,
      b: T,
      sigma_b: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `s` (`f64` or `f32`, unit events): the expected signal count. Limits: A finite number, 0 or more.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number above 0.
  - `sigma_b` (`f64` or `f32`, unit events): the uncertainty of the background count. Limits: A finite number, 0 or more.

- **Result:** type `T` (`f64` or `f32`). The expected discovery significance, in standard deviations.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::asimov_discovery_z_unc;
  let z = asimov_discovery_z_unc(10.0_f64, 100.0, 10.0)?;
  println!("{z:.4}");
  ```

  It prints:

  ```text
  0.6902
  ```

- **Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `asimov_exclusion_z`

- **In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:**

  ```rust
  pub fn asimov_exclusion_z<T: Float>(s: T, b: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `s` (`f64` or `f32`, unit events): the expected signal count. Limits: A finite number, 0 or more.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number above 0.

- **Result:** type `T` (`f64` or `f32`). The expected exclusion significance, in standard deviations.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::asimov_exclusion_z;
  let z = asimov_exclusion_z(10.0_f64, 100.0)?;
  println!("{z:.4}");
  ```

  It prints:

  ```text
  0.9685
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `cls_from_q`

- **In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:**

  ```rust
  pub fn cls_from_q<T: Float>(q: T, q_asimov: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `q` (`f64` or `f32`, no unit): the test statistic of the data. Limits: A finite number, 0 or more.
  - `q_asimov` (`f64` or `f32`, no unit): the test statistic of the Asimov data. Limits: A finite number, 0 or more.

- **Result:** type `T` (`f64` or `f32`). CLs, a number from 0 to 1.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::cls_from_q;
  let cls = cls_from_q(4.0_f64, 4.0)?;
  println!("{cls:.6}");
  ```

  It prints:

  ```text
  0.045500
  ```

- **Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `expected_cls_limit`

- **In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:**

  ```rust
  pub fn expected_cls_limit<T: Float>(
      sigma: T,
      cl: T,
      n_sigma: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `sigma` (`f64` or `f32`, no unit): the spread of the signal estimate. Limits: A finite number above 0.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.
  - `n_sigma` (`f64` or `f32`, unit standard deviations): the band, in standard deviations from the median (0 is the median). Limits: A finite number.

- **Result:** type `T` (`f64` or `f32`). The expected limit, in the unit of `sigma`.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::expected_cls_limit;
  let limit = expected_cls_limit(2.0_f64, 0.9, 0.0)?;
  println!("{limit:.4}");
  ```

  It prints:

  ```text
  3.2897
  ```

- **Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### `p_value_from_q`

- **In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:**

  ```rust
  pub fn p_value_from_q<T: Float>(q: T) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `q` (`f64` or `f32`, no unit): the test statistic. Limits: A finite number, 0 or more.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[p, z]`: the p-value and the significance in standard deviations.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::p_value_from_q;
  let [p, z] = p_value_from_q(4.0_f64)?;
  println!("p = {p:.6}, z = {z:.4}");
  ```

  It prints:

  ```text
  p = 0.022750, z = 2.0000
  ```

- **Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `p_value_q_tilde`

- **In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:**

  ```rust
  pub fn p_value_q_tilde<T: Float>(
      q: T,
      mu_over_sigma: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `q` (`f64` or `f32`, no unit): the test statistic. Limits: A finite number, 0 or more.
  - `mu_over_sigma` (`f64` or `f32`, unit none (ratio)): the tested signal divided by its spread. Limits: A finite number above 0.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[p, z]`: the p-value and the significance in standard deviations.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::p_value_q_tilde;
  let [p, z] = p_value_q_tilde(4.0_f64, 1.0)?;
  println!("p = {p:.6}, z = {z:.4}");
  ```

  It prints:

  ```text
  p = 0.006210, z = 2.5000
  ```

- **Method:** It uses the asymptotic formula with a boundary at zero signal.

### `cls_expected_limits`

- **In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:**

  ```rust
  pub fn cls_expected_limits<T: Float>(
      b: T,
      cl: T,
  ) -> Result<[T; 5], Error>
  ```

- **Inputs:**

  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number above 0, up to 10,000,000.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.

- **Result:** type `[T; 5]` (an array of 5 values of type `f64` or `f32`). Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::cls_expected_limits;
  let limits = cls_expected_limits(2.0_f64, 0.9)?;
  println!("{limits:.4?}");
  ```

  It prints:

  ```text
  [2.3026, 2.9949, 3.8774, 4.9259, 7.3058]
  ```

- **Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### `cls_upper_limit`

- **In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:**

  ```rust
  pub fn cls_upper_limit<T: Float>(
      n: u32,
      b: T,
      cl: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number from 0 to 10,000,000.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.

- **Result:** type `T` (`f64` or `f32`). The upper limit of the signal, as an expected count.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the search for the root fails (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::cls_upper_limit;
  let limit = cls_upper_limit(3, 2.0_f64, 0.9)?;
  println!("{limit:.4}");
  ```

  It prints:

  ```text
  4.9259
  ```

- **Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `cls_values`

- **In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:**

  ```rust
  pub fn cls_values<T: Float>(
      n: u32,
      s: T,
      b: T,
  ) -> Result<[T; 3], Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `s` (`f64` or `f32`, unit events): the expected signal count. Limits: A finite number, 0 or more.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number from 0 to 10,000,000.

  The sum `s + b` must also be at most 10,000,000.

- **Result:** type `[T; 3]` (an array of 3 values of type `f64` or `f32`). Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `CLb` is too small for the type (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::cls_values;
  let values = cls_values(3, 2.0_f64, 3.0)?;
  println!("{values:.4?}");
  ```

  It prints:

  ```text
  [0.2650, 0.6472, 0.4095]
  ```

- **Method:** It takes Poisson lower-tail sums and divides them.

### `discovery_count`

- **In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:**

  ```rust
  pub fn discovery_count<T: Float>(b: T, z: T) -> Result<u32, Error>
  ```

- **Inputs:**

  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number above 0, up to 10,000,000.
  - `z` (`f64` or `f32`, unit standard deviations): the significance you want, in standard deviations. Limits: A finite number above 0.

- **Result:** type `u32`. The smallest whole count that reaches the significance.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::discovery_count;
  let n = discovery_count(4.0_f64, 3.0)?;
  println!("{n}");
  ```

  It prints:

  ```text
  12
  ```

- **Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### `discovery_p_value`

- **In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:**

  ```rust
  pub fn discovery_p_value<T: Float>(
      n: u32,
      b: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 1 to 1,000,000.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number above 0, up to 10,000,000.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::discovery_p_value;
  let [p, z] = discovery_p_value(12, 4.0_f64)?;
  println!("p = {p:.6}, z = {z:.4}");
  ```

  It prints:

  ```text
  p = 0.000915, z = 3.1164
  ```

- **Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `lr_discovery_z`

- **In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:**

  ```rust
  pub fn lr_discovery_z<T: Float>(n: u32, b: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number above 0, up to 10,000,000.

- **Result:** type `T` (`f64` or `f32`). The significance in standard deviations. It is negative when `n` is below `b`.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::lr_discovery_z;
  let z = lr_discovery_z(12, 4.0_f64)?;
  println!("{z:.4}");
  ```

  It prints:

  ```text
  3.2197
  ```

- **Method:** It uses the signed square root of the likelihood ratio test statistic.

### `fc_acceptance`

- **In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:**

  ```rust
  pub fn fc_acceptance<T: Float>(
      mu: T,
      b: T,
      cl: T,
  ) -> Result<[u32; 2], Error>
  ```

- **Inputs:**

  - `mu` (`f64` or `f32`, unit events): the signal mean you test. Limits: A finite number from 0 to 10,000,000.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number from 0 to 10,000,000.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.

- **Result:** type `[u32; 2]`. A pair `[low, high]` of whole counts. Counts between them are accepted.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`). The sum `mu + b` must also be at most 10,000,000.
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fc_acceptance;
  let range = fc_acceptance(2.0_f64, 1.0, 0.9)?;
  println!("{range:?}");
  ```

  It prints:

  ```text
  [1, 6]
  ```

- **Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `fc_interval`

- **In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:**

  ```rust
  pub fn fc_interval<T: Float>(
      n: u32,
      b: T,
      cl: T,
      step: T,
      mu_max: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `b` (`f64` or `f32`, unit events): the expected background count. Limits: A finite number from 0 to 10,000,000.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.
  - `step` (`f64` or `f32`, unit events): the spacing of the signal values to try. Limits: A finite number above 0.
  - `mu_max` (`f64` or `f32`, unit events): the largest signal value to try. Limits: A finite number, 0 or more. `mu_max / step` must be at most 1,000,000.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[low, high]` of signal values on the grid.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fc_interval;
  let range = fc_interval(3, 1.0_f64, 0.9, 0.1, 15.0)?;
  println!("{range:.4?}");
  ```

  It prints:

  ```text
  [0.2000, 6.4000]
  ```

- **Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

### `gross_vitells_p_global`

- **In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:**

  ```rust
  pub fn gross_vitells_p_global<T: Float>(
      q: T,
      n_ref: T,
      q_ref: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `q` (`f64` or `f32`, no unit): the test statistic of the peak. Limits: A finite number, 0 or more.
  - `n_ref` (`f64` or `f32`, no unit): the expected number of up-crossings at the level `q_ref`. Limits: A finite number, 0 or more.
  - `q_ref` (`f64` or `f32`, no unit): the reference level. Limits: A finite number, 0 or more.

- **Result:** type `T` (`f64` or `f32`). The global p-value bound. It is not cut at 1.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::gross_vitells_p_global;
  let p = gross_vitells_p_global(25.0_f64, 2.0, 1.0)?;
  println!("{p:.8}");
  ```

  It prints:

  ```text
  0.00001258
  ```

- **Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `sidak_p_global`

- **In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:**

  ```rust
  pub fn sidak_p_global<T: Float>(
      p_local: T,
      trials: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `p_local` (`f64` or `f32`, unit none (fraction)): the local p-value. Limits: A finite number from 0 to 1.
  - `trials` (`f64` or `f32`, unit none (ratio)): the number of independent trials. Limits: A finite number, 1 or more.

- **Result:** type `T` (`f64` or `f32`). The global p-value, from 0 to 1.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::sidak_p_global;
  let p = sidak_p_global(0.01_f64, 100.0)?;
  println!("{p:.6}");
  ```

  It prints:

  ```text
  0.633968
  ```

- **Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `trials_factor`

- **In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:**

  ```rust
  pub fn trials_factor<T: Float>(
      q: T,
      n_ref: T,
      q_ref: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `q` (`f64` or `f32`, no unit): the test statistic of the peak. Limits: A finite number, 0 or more.
  - `n_ref` (`f64` or `f32`, no unit): the expected number of up-crossings at the level `q_ref`. Limits: A finite number, 0 or more.
  - `q_ref` (`f64` or `f32`, no unit): the reference level. Limits: A finite number, 0 or more.

- **Result:** type `T` (`f64` or `f32`). The ratio of the global p-value to the local p-value.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the local p-value is too small for the type (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::trials_factor;
  let t = trials_factor(25.0_f64, 2.0, 1.0)?;
  println!("{t:.4}");
  ```

  It prints:

  ```text
  43.8689
  ```

- **Method:** It divides `gross_vitells_p_global` by the local p-value.

### `central_interval`

- **In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:**

  ```rust
  pub fn central_interval<T: Float>(
      n: u32,
      cl: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[low, high]` of expected counts.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::central_interval;
  let range = central_interval(3, 0.9_f64)?;
  println!("{range:.4?}");
  ```

  It prints:

  ```text
  [0.8177, 7.7537]
  ```

- **Method:** It puts half of the missing probability in each tail.

### `lower_limit`

- **In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:**

  ```rust
  pub fn lower_limit<T: Float>(n: u32, cl: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.

- **Result:** type `T` (`f64` or `f32`). The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::lower_limit;
  let limit = lower_limit(3, 0.9_f64)?;
  println!("{limit:.4}");
  ```

  It prints:

  ```text
  1.1021
  ```

- **Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `upper_limit`

- **In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:**

  ```rust
  pub fn upper_limit<T: Float>(n: u32, cl: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `cl` (`f64` or `f32`, unit none (fraction)): the confidence level, as a fraction (0.9 means 90 percent). Limits: A finite number above 0 and below 1.

- **Result:** type `T` (`f64` or `f32`). The upper limit of the mean, as an expected count.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::upper_limit;
  let limit = upper_limit(3, 0.9_f64)?;
  println!("{limit:.4}");
  ```

  It prints:

  ```text
  6.6808
  ```

- **Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `normal_cdf`

- **In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:**

  ```rust
  pub fn normal_cdf<T: Float>(z: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `z` (`f64` or `f32`, unit standard deviations): the distance from the middle, in standard deviations. Limits: Any number that is not NaN.

- **Result:** type `T` (`f64` or `f32`). The lower-tail probability, from 0 to 1.

- **Errors:**

  - Cause: `z` is NaN (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::normal_cdf;
  let p = normal_cdf(1.96_f64)?;
  println!("{p:.6}");
  ```

  It prints:

  ```text
  0.975002
  ```

- **Method:** It uses the error function.

### `normal_sf`

- **In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- **Call:**

  ```rust
  pub fn normal_sf<T: Float>(z: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `z` (`f64` or `f32`, unit standard deviations): the distance from the middle, in standard deviations. Limits: Any number that is not NaN (not a number).

- **Result:** type `T` (`f64` or `f32`). The upper-tail probability, from 0 to 1.

- **Errors:**

  - Cause: `z` is NaN (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::normal_sf;
  let q = normal_sf(1.96_f64)?;
  println!("{q:.6}");
  ```

  It prints:

  ```text
  0.024998
  ```

- **Method:** It uses the complementary error function, so small tails stay exact.

### `z_from_p`

- **In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:**

  ```rust
  pub fn z_from_p<T: Float>(p: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `p` (`f64` or `f32`, unit none (fraction)): the p-value (a probability). Limits: At least the smallest normal number of the type, and below 1.

- **Result:** type `T` (`f64` or `f32`). The significance `z`, in standard deviations.

- **Errors:**

  - Cause: `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::z_from_p;
  let z = z_from_p(0.025_f64)?;
  println!("{z:.4}");
  ```

  It prints:

  ```text
  1.9600
  ```

- **Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### `li_ma_z`

- **In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:**

  ```rust
  pub fn li_ma_z<T: Float>(
      n_on: u32,
      n_off: u32,
      alpha: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `n_on` (`u32`, unit events): the count in the signal region. Limits: A whole number, 0 to 1,000,000.
  - `n_off` (`u32`, unit events): the count in the control region. Limits: A whole number, 0 to 1,000,000.
  - `alpha` (`f64` or `f32`, unit none (ratio)): the ratio of the exposure of the signal region to that of the control region. Limits: A finite number above 0.

- **Result:** type `T` (`f64` or `f32`). The significance in standard deviations. It is 0 when both counts are 0.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::li_ma_z;
  let z = li_ma_z(15, 40, 0.25_f64)?;
  println!("{z:.4}");
  ```

  It prints:

  ```text
  1.2961
  ```

- **Method:** It uses the signed square root of the likelihood ratio.

### `onoff_profile_b`

- **In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:**

  ```rust
  pub fn onoff_profile_b<T: Float>(
      n_on: u32,
      n_off: u32,
      tau: T,
      s: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `n_on` (`u32`, unit events): the count in the signal region. Limits: A whole number, 0 to 1,000,000.
  - `n_off` (`u32`, unit events): the count in the control region. Limits: A whole number, 0 to 1,000,000.
  - `tau` (`f64` or `f32`, unit none (ratio)): the ratio of the control exposure to the signal exposure. Limits: A finite number above 0.
  - `s` (`f64` or `f32`, unit events): the fixed signal count. Limits: A finite number, 0 or more.

- **Result:** type `T` (`f64` or `f32`). The fitted background in the signal region, as an expected count.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::onoff_profile_b;
  let b = onoff_profile_b(15, 40, 4.0_f64, 2.0)?;
  println!("{b:.4}");
  ```

  It prints:

  ```text
  10.5208
  ```

- **Method:** It solves a quadratic equation in closed form.

### `onoff_q`

- **In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:**

  ```rust
  pub fn onoff_q<T: Float>(
      n_on: u32,
      n_off: u32,
      tau: T,
      s: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `n_on` (`u32`, unit events): the count in the signal region. Limits: A whole number, 0 to 1,000,000.
  - `n_off` (`u32`, unit events): the count in the control region. Limits: A whole number, 0 to 1,000,000.
  - `tau` (`f64` or `f32`, unit none (ratio)): the ratio of the control exposure to the signal exposure. Limits: A finite number above 0.
  - `s` (`f64` or `f32`, unit events): the signal count to test. Limits: A finite number, 0 or more.

- **Result:** type `T` (`f64` or `f32`). The test statistic `q`, 0 or more.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table. Change the inputs so that the result fits the number type, for example a smaller count or a larger background.

- **Example:**

  ```rust
  use ricemath_phys_stats::onoff_q;
  let q = onoff_q(15, 40, 4.0_f64, 2.0)?;
  println!("{q:.4}");
  ```

  It prints:

  ```text
  0.5662
  ```

- **Method:** It compares the likelihood at the fitted background with the best fit.

### `fc_gauss_acceptance`

- **In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:**

  ```rust
  pub fn fc_gauss_acceptance<T: Float>(
      m: T,
      cl: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `m` (`f64` or `f32`, unit none (units of the standard deviation)): the true mean. Limits: A finite number, 0 or more.
  - `cl` (`f64` or `f32`, unit none (probability)): the confidence level. Limits: A finite number above 0 and below 1.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[x1, x2]`, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

- **Errors:**

  - Cause: `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fc_gauss_acceptance;
  let r = fc_gauss_acceptance(10.0_f64, 0.9)?;
  println!("{r:?}");
  ```

  It prints:

  ```text
  [8.355146373048527, 11.644853626951473]
  ```

- **Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### `fc_gauss_interval`

- **In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:**

  ```rust
  pub fn fc_gauss_interval<T: Float>(
      x: T,
      cl: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `x` (`f64` or `f32`, unit none (units of the standard deviation)): the measured value. Limits: A finite number of any sign.
  - `cl` (`f64` or `f32`, unit none (probability)): the confidence level. Limits: A finite number above 0 and below 1.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[lo, hi]`, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

- **Errors:**

  - Cause: `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fc_gauss_interval;
  let r = fc_gauss_interval(1.0_f64, 0.9)?;
  println!("{r:?}");
  ```

  It prints:

  ```text
  [0.0, 2.6448536269514724]
  ```

- **Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### `fc_gauss_interval_sigma`

- **In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:**

  ```rust
  pub fn fc_gauss_interval_sigma<T: Float>(
      x: T,
      sigma: T,
      cl: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `x` (`f64` or `f32`, unit same unit as `sigma`): the measured value. Limits: A finite number of any sign.
  - `sigma` (`f64` or `f32`, unit same unit as `x`): the standard deviation of the measurement. Limits: A finite number above 0.
  - `cl` (`f64` or `f32`, unit none (probability)): the confidence level. Limits: A finite number above 0 and below 1.

- **Result:** type `[T; 2]` (an array of 2 values of type `f64` or `f32`). A pair `[lo, hi]`, in the unit of `x`.

- **Errors:**

  - Cause: an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fc_gauss_interval_sigma;
  let r = fc_gauss_interval_sigma(2.0_f64, 2.0, 0.9)?;
  println!("{r:?}");
  ```

  It prints:

  ```text
  [0.0, 5.289707253902945]
  ```

- **Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

### `onoff_p_bi`

- **In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:**

  ```rust
  pub fn onoff_p_bi<T: Float>(
      n_on: u32,
      n_off: u32,
      tau: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `n_on` (`u32`, unit events): the count in the signal region. Limits: A whole number, 0 to 1,000,000.
  - `n_off` (`u32`, unit events): the count in the control region. Limits: A whole number, 0 to 1,000,000.
  - `tau` (`f64` or `f32`, unit none (ratio)): the ratio of the control exposure to the signal exposure. Limits: A finite number above 0.

- **Result:** type `T`, the p-value in 0 to 1. For `n_on = 0` it is 1.

- **Errors:**

  - Cause: `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or the incomplete beta function has no value (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::onoff_p_bi;
  let r = onoff_p_bi(10, 5, 2.0_f64)?;
  println!("{r:.4}");
  ```

  It prints:

  ```text
  0.0085
  ```

- **Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

### `onoff_z_bi`

- **In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:**

  ```rust
  pub fn onoff_z_bi<T: Float>(
      n_on: u32,
      n_off: u32,
      tau: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `n_on` (`u32`, unit events): the count in the signal region. Limits: A whole number, 1 to 1,000,000.
  - `n_off` (`u32`, unit events): the count in the control region. Limits: A whole number, 0 to 1,000,000.
  - `tau` (`f64` or `f32`, unit none (ratio)): the ratio of the control exposure to the signal exposure. Limits: A finite number above 0.

- **Result:** type `T`, the significance in standard deviations. It is negative when the p-value is above 1/2.

- **Errors:**

  - Cause: `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::onoff_z_bi;
  let r = onoff_z_bi(10, 5, 2.0_f64)?;
  println!("{r:.4}");
  ```

  It prints:

  ```text
  2.3865
  ```

- **Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

### `poisson_cdf`

- **In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:**

  ```rust
  pub fn poisson_cdf<T: Float>(n: u32, mu: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `mu` (`f64` or `f32`, unit events): the expected number of events. Limits: A finite number from 0 to 10,000,000.

- **Result:** type `T` (`f64` or `f32`). The probability of `n` events or fewer, from 0 to 1.

- **Errors:**

  - Cause: `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::poisson_cdf;
  let p = poisson_cdf(3, 2.5_f64)?;
  println!("{p:.6}");
  ```

  It prints:

  ```text
  0.757576
  ```

- **Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `poisson_pmf`

- **In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:**

  ```rust
  pub fn poisson_pmf<T: Float>(n: u32, mu: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `mu` (`f64` or `f32`, unit events): the expected number of events. Limits: A finite number from 0 to 10,000,000.

- **Result:** type `T` (`f64` or `f32`). The probability of exactly `n` events, from 0 to 1.

- **Errors:**

  - Cause: `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::poisson_pmf;
  let p = poisson_pmf(3, 2.5_f64)?;
  println!("{p:.6}");
  ```

  It prints:

  ```text
  0.213763
  ```

- **Method:** It works in logarithms, so large counts do not overflow.

### `poisson_sf`

- **In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:**

  ```rust
  pub fn poisson_sf<T: Float>(n: u32, mu: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit events): the number of events you counted. Limits: A whole number, 0 to 1,000,000.
  - `mu` (`f64` or `f32`, unit events): the expected number of events. Limits: A finite number from 0 to 10,000,000.

- **Result:** type `T` (`f64` or `f32`). The probability of `n` events or more, from 0 to 1.

- **Errors:**

  - Cause: `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::poisson_sf;
  let p = poisson_sf(3, 2.5_f64)?;
  println!("{p:.6}");
  ```

  It prints:

  ```text
  0.456187
  ```

- **Method:** It uses the upper tail directly, so a small tail keeps its digits.

## Additional measured-input forms

### beta_cdf_u

**In plain words:** Returns `beta_cdf` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `beta_cdf`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `beta_cdf`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`beta_cdf_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.beta_cdf_u.html).

### beta_quantile_u

**In plain words:** Returns `beta_quantile` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `beta_quantile`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `beta_quantile`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`beta_quantile_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.beta_quantile_u.html).

### fc_gauss_acceptance_u

**In plain words:** Returns `fc_gauss_acceptance` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fc_gauss_acceptance`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fc_gauss_acceptance`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fc_gauss_acceptance_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.fc_gauss_acceptance_u.html).

### fc_gauss_interval_u

**In plain words:** Returns `fc_gauss_interval` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fc_gauss_interval`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fc_gauss_interval`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fc_gauss_interval_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.fc_gauss_interval_u.html).

### fc_gauss_interval_sigma_u

**In plain words:** Returns `fc_gauss_interval_sigma` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fc_gauss_interval_sigma`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fc_gauss_interval_sigma`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fc_gauss_interval_sigma_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.fc_gauss_interval_sigma_u.html).

### fraction_interval_bayes_u

**In plain words:** Returns `fraction_interval_bayes` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_interval_bayes`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_interval_bayes`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_interval_bayes_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.fraction_interval_bayes_u.html).

### fraction_median_bayes_u

**In plain words:** Returns `fraction_median_bayes` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_median_bayes`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_median_bayes`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_median_bayes_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.fraction_median_bayes_u.html).

### fraction_interval_exact_u

**In plain words:** Returns `fraction_interval_exact` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_interval_exact`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_interval_exact`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_interval_exact_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.fraction_interval_exact_u.html).

### fraction_interval_wilson_u

**In plain words:** Returns `fraction_interval_wilson` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `fraction_interval_wilson`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `fraction_interval_wilson`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`fraction_interval_wilson_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.fraction_interval_wilson_u.html).

### onoff_p_bi_u

**In plain words:** Returns `onoff_p_bi` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `onoff_p_bi`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `onoff_p_bi`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`onoff_p_bi_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.onoff_p_bi_u.html).

### onoff_z_bi_u

**In plain words:** Returns `onoff_z_bi` with a standard deviation for independent measured inputs.

**Inputs:** Use the inputs and units of `onoff_z_bi`; replace real-valued arguments with `Measured<T>`. Counts and other settings stay unchanged.

**Result:** The plain result, bit for bit, with its propagated standard deviation and an optional warning near a domain limit. Array results contain one `Uncertain<T>` per endpoint.

**Errors:** The errors of `onoff_z_bi`, or an error when a varied input has no single finite slope or the propagated spread is not representable.

**Precision:** First-order propagation with checked numerical slopes in `f64`, rounded to the output type. Use small independent input uncertainties; a corner or an infinite slope has no result.

**Example:** See the executable example for [`onoff_z_bi_u`](https://docs.rs/ricemath-phys-stats/latest/ricemath_phys_stats/uncertain_rest/fn.onoff_z_bi_u.html).

## Errors

`Error` is a public enum. It is non-exhaustive: new variants can come in a later release. It implements `Display` and `core::error::Error`.

- `Error::InvalidInput { name, reason }` names the first invalid argument and says why. Correct that argument.
- `Error::NoValue { reason }` means that the inputs are valid but the result does not exist in the number type, or that the search cannot finish in its bounds. Examples are a tiny CLs denominator and a result that is not finite.

Limits that apply to many functions:

- Counts are `u32`, at most `MAX_COUNT = 1_000_000`.
- A Poisson mean that the library checks is in `[0, MAX_MEAN = 10_000_000]`.
- Confidence levels are finite and in `(0, 1)`.
- Asimov and observed-count significances need a positive background. `discovery_p_value` needs a positive count. `lr_discovery_z` accepts zero.
- `cls_expected_limits` needs a positive background.
- On/off exposure ratios and the asymptotic `sigma` are positive. Signals are not negative.
- Feldman-Cousins needs a positive `step` and `mu_max / step <= MAX_COUNT`. A grid with no accepted point, or with an accepted upper end, gives `NoValue`.
- `z_from_p` accepts p-values from the smallest positive normal value of the type up to one, without one. Outside this domain it returns `InvalidInput`. `discovery_p_value` returns `NoValue` if its p-value is outside that domain.
- Tail functions can return zero when the result is too small for the type.
- `normal_cdf` and `normal_sf` accept infinite `z` and reject NaN.
- `sidak_p_global` accepts `p_local` in `[0, 1]` and finite `trials >= 1`.

## Number types

The sealed `Float` trait supports `f32` and `f64`. A user cannot add more types.
Select the type with a suffix on a literal: `3.2_f64` for double precision, or `3.2_f32` for single precision.
All inputs of one call have the same float type, and the result has that type.
Counts are always `u32`.

Each plain function name, such as `normal_sf`, takes `f64`; `normal_sf(2.0_f64)` gives about `0.02275013194817921`. The `_f32` form takes `f32` and rounds one time; `normal_sf_f32(2.0_f32)` gives about `0.022750132`. The `_u` form takes measured numbers; `normal_sf_u(Measured::new(2.0_f64, 0.0).unwrap())` gives a value of about `0.02275013194817921` with standard deviation `0.0`. The `_ratio` form takes integers and exact ratios; `normal_sf_ratio((2, 1))` gives `Ok(0.02275013194817921)`. A ratio result is exact only when that function's formula is listed in the number forms table; otherwise its inputs are converted to `f64` once and it returns the plain `f64` result. An integer that `f64` cannot hold exactly, such as `9_007_199_254_740_993_i64`, is an error. The complete list is in `docs/number-forms.tsv`.

## Accuracy

The team compared each function with a high-precision reference calculation. The reference uses the mpmath library at 60 digits. For some functions it also uses scipy and numpy in `f64`. The team also tests identities, monotonicity and round trips.
The comparison covers all 30 functions in both float types. It has 532 `f64` checks and 517 `f32` checks. A check compares one output value or one expected error. These counts are not the count of distinct experiments.
Each check has a bound: `|result - reference| <= k * eps * scale`. `eps` is the rounding step of the float type. The table gives the largest error that the team measured, in units of `eps * scale`. It is not in units of the bound, and it is not a guarantee of accuracy for all inputs.

| Function | Largest error `f64` | Largest error `f32` |
|---|---:|---:|
| `normal_sf` | 2.430e+02 | 8.691e+00 |
| `normal_cdf` | 2.430e+02 | 6.429e-01 |
| `z_from_p` | 6.954e+02 | 4.241e+02 |
| `poisson_pmf` | 9.156e+01 | 3.627e+01 |
| `poisson_cdf` | 1.135e+02 | 1.929e+02 |
| `poisson_sf` | 2.790e+02 | 2.429e+02 |
| `upper_limit` | 1.897e+00 | 1.160e+00 |
| `lower_limit` | 1.218e+00 | 3.012e+00 |
| `central_interval` | 1.548e+00 | 1.529e+00 |
| `asimov_discovery_z` | 1.814e+00 | 1.303e+00 |
| `asimov_discovery_z_unc` | 1.799e+00 | 3.197e+00 |
| `asimov_exclusion_z` | 1.150e+00 | 1.037e+00 |
| `discovery_p_value` | 2.850e+02 | 1.361e+02 |
| `lr_discovery_z` | 9.997e-01 | 9.736e-01 |
| `discovery_count` | 0.000e+00 | 0.000e+00 |
| `cls_values` | 4.052e+00 | 1.239e+01 |
| `cls_upper_limit` | 2.218e+00 | 4.551e+00 |
| `cls_expected_limits` | 5.814e+00 | 6.916e+00 |
| `fc_acceptance` | 0.000e+00 | 0.000e+00 |
| `fc_interval` | 0.000e+00 | 1.922e+02 |
| `p_value_from_q` | 7.258e+02 | 3.764e+00 |
| `p_value_q_tilde` | 2.202e+02 | 3.525e+01 |
| `cls_from_q` | 5.478e+00 | 3.890e+00 |
| `expected_cls_limit` | 1.039e+01 | 1.384e+01 |
| `li_ma_z` | 1.000e+06 | 1.678e+06 |
| `onoff_profile_b` | 7.040e-01 | 1.093e+00 |
| `onoff_q` | 3.095e+09 | 8.389e+06 |
| `gross_vitells_p_global` | 7.318e+00 | 3.764e+00 |
| `trials_factor` | 2.005e+01 | 1.412e+01 |
| `sidak_p_global` | 8.551e-01 | 3.787e-01 |

The full report is in [validation-report.json](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/validation-report.json).

## Numbers with an uncertainty

You can give an input as a measured number: a value and its standard
deviation (`std_dev`). The call returns the result and its `std_dev`.
The plain call above does not change.

The `Measured` type is shared by the ricemath libraries (it comes from `ricemath-core`), so one measured value goes into a `_u` function of any of them with no conversion.

```rust
use ricemath_phys_stats::poisson::{poisson_sf, poisson_sf_u};
use ricemath_phys_stats::uncertain::Measured;
let p = poisson_sf(10, 3.2_f64).unwrap();           // plain
let mu = Measured::new(3.2_f64, 0.3).unwrap();
let r = poisson_sf_u(10, mu).unwrap();              // with uncertainty
// r.value has the same bits as p; r.std_dev is the +/- of the result
```

Read the [guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md)
for warnings, correlated inputs and outputs that are unavailable.

## Sources

The [bibliography](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/bibliography.md) names the source of each function.

The formulas come from the mathematics of the normal and Poisson distributions and of likelihood ratios. The methods and their sources are:

- Feldman-Cousins intervals: Feldman and Cousins (1998).
- Asymptotic formulas and Asimov data: Cowan, Cranmer, Gross and Vitells (2011), and Cowan (2012).
- CLs limits: Read (2002).
- Li-Ma significance: Li and Ma (1983).
- Look-elsewhere correction: Gross and Vitells (2010).
- Poisson probabilities: Loader (2000).
- Classical Poisson limits: Garwood (1936).

The authors did not read the text of these papers to get the formulas. The table in PROVENANCE.md has a `Read` column that says `none` for each of them.
The reference values for the tests come from mpmath, numpy and scipy (BSD-3-Clause). The authors called these packages and did not read their source.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/PROVENANCE.md) for the details and [NOTICE](https://github.com/ricemath/ricemath-phys-stats/blob/main/NOTICE) for third-party material.

### `beta_cdf`

- **In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

- **Call:**

  ```rust
  pub fn beta_cdf<T: Float>(x: T, a: T, b: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (unit none or events): a number from 0 to 1. Limits: as stated.
  - `a` (unit none or events): the first shape, finite, above 0, at most 2,000,000. Limits: as stated.
  - `b` (unit none or events): the second shape, finite, above 0, at most 2,000,000. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. The regularized incomplete beta function, a number from 0 to 1. No unit.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the series does not converge (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::beta_cdf;
  let v = beta_cdf(0.5_f64, 3.0, 1.0)?;
  println!("{v:.4}");
  ```

  It prints:

  ```text
  0.1250
  ```

- **Method:** It sums a continued fraction and uses the mirror form `1 - I(1-x; b, a)` for large `x`.


### `beta_quantile`

- **In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

- **Call:**

  ```rust
  pub fn beta_quantile<T: Float>(p: T, a: T, b: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `p` (unit none or events): a probability, above 0 and below 1. Limits: as stated.
  - `a` (unit none or events): the first shape, above 0, at most 2,000,000. Limits: as stated.
  - `b` (unit none or events): the second shape, above 0, at most 2,000,000. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is below the smallest normal number (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::beta_quantile;
  let x = beta_quantile(0.25_f64, 1.0, 1.0)?;
  println!("{x:.4}");
  ```

  It prints:

  ```text
  0.2500
  ```

- **Method:** It halves the range 0 to 1 until no float lies between the ends.


### `fraction_interval_bayes`

- **In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

- **Call:**

  ```rust
  pub fn fraction_interval_bayes<T: Float>(
      k: u32,
      n: u32,
      cl: T,
      prior_a: T,
      prior_b: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `k` (unit none or events): the number of successes. A whole number, 0 to `n`. Limits: as stated.
  - `n` (unit none or events): the number of trials. A whole number, 1 to 1,000,000. Limits: as stated.
  - `cl` (unit none or events): the central confidence level, above 0 and below 1. There is no default. Limits: as stated.
  - `prior_a` (unit none or events): the prior shapes, above 0, at most 1,000,000. 1 and 1 is the uniform prior; 0.5 and 0.5 is the Jeffreys prior. Limits: as stated.
  - `prior_b` (unit none or events): the prior shapes, above 0, at most 1,000,000. 1 and 1 is the uniform prior; 0.5 and 0.5 is the Jeffreys prior. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. `[low, high]`, two numbers from 0 to 1.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile has no value (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fraction_interval_bayes;
  let cl = 0.683_f64;
  let [low, high] = fraction_interval_bayes(3, 10, cl, 1.0, 1.0)?;
  println!("{low:.3} {high:.3}");
  ```

  It prints:

  ```text
  0.199 0.469
  ```

- **Method:** It takes the quantiles at `alpha/2` and `1 - alpha/2` of the Beta(k + prior_a, n - k + prior_b) posterior, with `alpha = 1 - cl`.


### `fraction_median_bayes`

- **In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

- **Call:**

  ```rust
  pub fn fraction_median_bayes<T: Float>(
      k: u32,
      n: u32,
      prior_a: T,
      prior_b: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `k` (unit none or events): the number of successes. A whole number, 0 to `n`. Limits: as stated.
  - `n` (unit none or events): the number of trials. A whole number, 1 to 1,000,000. Limits: as stated.
  - `prior_a` (unit none or events): the prior shapes, above 0, at most 1,000,000. There is no default. Limits: as stated.
  - `prior_b` (unit none or events): the prior shapes, above 0, at most 1,000,000. There is no default. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. The median, a number from 0 to 1.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the quantile has no value (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fraction_median_bayes;
  let m = fraction_median_bayes(0, 10, 1.0_f64, 1.0)?;
  println!("{m:.4}");
  ```

  It prints:

  ```text
  0.0611
  ```

- **Method:** It is the quantile at 1/2 of the posterior of [fraction_interval_bayes](#fraction_interval_bayes).


### `fraction_interval_exact`

- **In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

- **Call:**

  ```rust
  pub fn fraction_interval_exact<T: Float>(
      k: u32,
      n: u32,
      cl: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `k` (unit none or events): the number of successes. A whole number, 0 to `n`. Limits: as stated.
  - `n` (unit none or events): the number of trials. A whole number, 1 to 1,000,000. Limits: as stated.
  - `cl` (unit none or events): the central confidence level, above 0 and below 1. There is no default. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. `[low, high]`, two numbers from 0 to 1. `low` is 0 for `k = 0` and `high` is 1 for `k = n`.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile has no value (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fraction_interval_exact;
  let [low, high] = fraction_interval_exact(3, 10, 0.95_f64)?;
  println!("{low:.4} {high:.4}");
  ```

  It prints:

  ```text
  0.0667 0.6525
  ```

- **Method:** It uses the beta quantiles `beta_quantile(alpha/2, k, n-k+1)` and `beta_quantile(1 - alpha/2, k+1, n-k)`.


### `fraction_interval_wilson`

- **In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

- **Call:**

  ```rust
  pub fn fraction_interval_wilson<T: Float>(
      k: u32,
      n: u32,
      cl: T,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `k` (unit none or events): the number of successes. A whole number, 0 to `n`. Limits: as stated.
  - `n` (unit none or events): the number of trials. A whole number, 1 to 1,000,000. Limits: as stated.
  - `cl` (unit none or events): the central confidence level, above 0 and below 1. There is no default. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. `[low, high]`, two numbers from 0 to 1.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::fraction_interval_wilson;
  let [low, high] = fraction_interval_wilson(3, 10, 0.95_f64)?;
  println!("{low:.4} {high:.4}");
  ```

  It prints:

  ```text
  0.1078 0.6032
  ```

- **Method:** It solves `(k/n - p)^2 = z^2 p (1-p) / n` for `p`, with `z = z_from_p(alpha/2)`, and finds the second root without a subtraction.


### `count_ratio_interval`

- **In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

- **Call:**

  ```rust
  pub fn count_ratio_interval<T: Float>(
      a: u32,
      b: u32,
      exposure_a: T,
      exposure_b: T,
      cl: T,
      method: RatioMethod<T>,
  ) -> Result<(T, Option<T>), Error>
  ```

- **Inputs:**

  - `a`, `b` (unit events): the two counts. Whole numbers; `a + b` is 1 to 1,000,000. Limits: as stated.
  - `exposure_a`, `exposure_b` (unit of exposure): the exposures. Finite numbers above 0. Limits: as stated.
  - `cl` (unit none): the central confidence level, above 0 and below 1. There is no default. Limits: as stated.
  - `method` (unit none): `RatioMethod::Exact`, `Wilson` or `Bayes { prior_a, prior_b }`. Limits: priors above 0 and at most 1e6.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. The pair `(low, high)` for the ratio of the rates; `high` is `None` when the upper limit does not exist (`b = 0` with Exact or Wilson).

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or both counts are 0.
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::count_ratio_interval;
  use ricemath_phys_stats::RatioMethod;
  let m = RatioMethod::Exact;
  let (low, high) = count_ratio_interval(5, 2, 1.0_f64, 1.0, 0.9, m)?;
  println!("{low:.3} {:.3}", high.unwrap_or(f64::NAN));
  ```

  It prints:

  ```text
  0.518 17.735
  ```

- **Other languages:** Fortran, MATLAB, COBOL, Perl and the Excel XLL have both functions over the C library. A limit that does not exist is NaN with a status or kind in Fortran, MATLAB and COBOL, `undef` with the kind `absent_limit` in Perl, and the cell error `#N/A` in the XLL.

- **Method:** Given `a + b`, the count `a` is binomial with `p = r ea / (r ea + eb)`. It takes the limits of `p` from `fraction_interval_exact`, `fraction_interval_wilson` or `fraction_interval_bayes`, and maps them to `r = (p / (1 - p)) (eb / ea)`. The background is not subtracted.

- **Sources:** see `spec/count_ratio.yaml` and `docs/expansion/count-ratio.md`. Przyborowski and Wilenski (1940), Biometrika 31(3-4), 313-323, doi:10.1093/biomet/31.3-4.313; Clopper and Pearson (1934), Biometrika 26(4), 404-413, doi:10.1093/biomet/26.4.404; Wilson (1927), J. Am. Stat. Assoc. 22(158), 209-212, doi:10.1080/01621459.1927.10502953; Park et al. (2006), Astrophys. J. 652(1), 610-628, doi:10.1086/507406. Not read for this row.


### `hardness_ratio_interval`

- **In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

- **Call:**

  ```rust
  pub fn hardness_ratio_interval<T: Float>(
      hard: u32,
      soft: u32,
      exposure_hard: T,
      exposure_soft: T,
      cl: T,
      method: RatioMethod<T>,
  ) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `hard`, `soft` (unit events): the two counts. Whole numbers; `a + b` is 1 to 1,000,000. Limits: as stated.
  - `exposure_hard`, `exposure_soft` (unit of exposure): the exposures. Finite numbers above 0. Limits: as stated.
  - `cl` (unit none): the central confidence level, above 0 and below 1. There is no default. Limits: as stated.
  - `method` (unit none): `RatioMethod::Exact`, `Wilson` or `Bayes { prior_a, prior_b }`. Limits: priors above 0 and at most 1e6.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. `[low, high]`, two numbers from -1 to 1.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or both counts are 0.
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::hardness_ratio_interval;
  use ricemath_phys_stats::RatioMethod;
  let m = RatioMethod::Exact;
  let [lo, hi] = hardness_ratio_interval(5, 2, 1.0_f64, 1.0, 0.9, m)?;
  println!("{lo:.3} {hi:.3}");
  ```

  It prints:

  ```text
  -0.317 0.893
  ```

- **Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`. For equal exposure this is `2 p - 1`. A missing upper limit of `r` gives 1. The background is not subtracted.

- **Sources:** see `spec/count_ratio.yaml` and `docs/expansion/count-ratio.md`. Przyborowski and Wilenski (1940), Biometrika 31(3-4), 313-323, doi:10.1093/biomet/31.3-4.313; Clopper and Pearson (1934), Biometrika 26(4), 404-413, doi:10.1093/biomet/26.4.404; Wilson (1927), J. Am. Stat. Assoc. 22(158), 209-212, doi:10.1080/01621459.1927.10502953; Park et al. (2006), Astrophys. J. 652(1), 610-628, doi:10.1086/507406. Not read for this row.


### `cash`

- **In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

- **Call:**

  ```rust
  pub fn cash<T: Float>(counts: &[u32], model: &[T]) -> Result<T, Error>
  ```

- **Inputs:**

  - `counts` (unit none or events): the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin. Limits: as stated.
  - `model` (unit none or events): the expected count per bin. A slice of the same length, each 0 to 10,000,000. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. `C = 2 sum (m - n ln m)`, no unit.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::cash;
  let c = cash(&[3, 0, 5], &[2.0_f64, 1.0, 4.0])?;
  println!("{c:.4}");
  ```

  It prints:

  ```text
  -4.0218
  ```

- **Method:** It sums the Poisson log-likelihood terms that depend on the model.


### `cstat`

- **In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

- **Call:**

  ```rust
  pub fn cstat<T: Float>(
      counts: &[u32],
      model: &[T],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `counts` (unit none or events): the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin. Limits: as stated.
  - `model` (unit none or events): the expected count per bin. A slice of the same length, each 0 to 10,000,000. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. A number, 0 or more.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::cstat;
  let c = cstat(&[3, 0, 5], &[2.0_f64, 1.0, 4.0])?;
  println!("{c:.4}");
  ```

  It prints:

  ```text
  2.6642
  ```

- **Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.


### `cstat_expected`

- **In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

- **Call:**

  ```rust
  pub fn cstat_expected<T: Float>(model: &[T]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  - `model` (unit none or events): the expected counts. A slice, at least 1, each above 0 and at most 900,000. The values are taken as known, not fitted. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. `[mean, variance]`, two numbers.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::cstat_expected;
  let [mean, variance] = cstat_expected(&[10000.0_f64])?;
  println!("{mean:.3} {variance:.3}");
  ```

  It prints:

  ```text
  1.000 2.000
  ```

- **Method:** It sums the exact Poisson terms for counts within 12 standard deviations of each mean, plus 40.


### `wstat`

- **In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

- **Call:**

  ```rust
  pub fn wstat<T: Float>(
      on_counts: &[u32],
      off_counts: &[u32],
      tau: T,
      model_signal: &[T],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `on_counts` (unit none or events): the counts in the signal region. A slice, each 0 to 1,000,000, at least 1. Limits: as stated.
  - `off_counts` (unit none or events): the counts in the control region. Same length. Limits: as stated.
  - `tau` (unit none or events): the control exposure divided by the signal exposure. Finite, above 0. Limits: as stated.
  - `model_signal` (unit none or events): the expected signal per bin. Same length, each 0 or more. Limits: as stated.

- **Result:** type `T` (`f64` or `f32`), or `[T; 2]` for an interval. A number, 0 or more.

- **Errors:**

  - Cause: an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin gives no value (`Error::NoValue`).
  - Correct: Give each input a value inside the limits of the Inputs table.

- **Example:**

  ```rust
  use ricemath_phys_stats::wstat;
  let w = wstat(&[15], &[40], 4.0_f64, &[2.0])?;
  println!("{w:.4}");
  ```

  It prints:

  ```text
  0.5662
  ```

- **Method:** It sums [onoff_q](#onoff_q) over the bins; each background is at its best value.

### `onoff_profile_b_batch`

**In plain words:** Profiles the background for each set of on/off inputs. Each result has the same bits or error as the scalar function.

`onoff_profile_b_batch(n_on, n_off, tau, s, out)` accepts input slices and a mutable slice of `Result<T, Error>`, for `f32` or `f64`. Each lane follows the input limits of `onoff_profile_b`. Empty slices are accepted.

All slices must have the length of `n_on`. A wrong length returns `BatchError::LengthMismatch { name, expected, found }` before writing any output. Lengths are checked in order: `n_off`, `tau`, `s`, `out`. Invalid inputs produce a scalar error in that lane; other lanes continue.

### `batch_kernel`

**In plain words:** Names the kernel used by the Rust batch functions.

`batch_kernel()` takes no inputs. It returns `"avx2"` or `"neon"` when the
`simd` feature selects that kernel. Otherwise, it returns `"scalar"`. It cannot
fail. Example: `assert!(["scalar", "avx2", "neon"].contains(&ricemath_phys_stats::batch_kernel()));`

## Release notes

The newest release is first.

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Rust 0.1.1 (2026-12-08)

- A README for users of the crate on crates.io.
- No change to the 30 functions.

### Rust 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-phys-stats` on crates.io.

- Gaussian tails and significance: `normal_sf`, `normal_cdf`, `z_from_p`.
- Stable Poisson probabilities: `poisson_pmf`, `poisson_cdf`, `poisson_sf`.
- Classical Poisson limits: `upper_limit`, `lower_limit`, `central_interval` (Garwood).
- Asimov significance: `asimov_discovery_z`, `asimov_discovery_z_unc`, `asimov_exclusion_z`.
- Observed count significance: `discovery_p_value`, `lr_discovery_z`, `discovery_count`.
- CLs method and expected bands: `cls_values`, `cls_upper_limit`, `cls_expected_limits`.
- Feldman-Cousins Poisson intervals: `fc_acceptance`, `fc_interval`.
- Asymptotic profile likelihood: `p_value_from_q`, `p_value_q_tilde`, `cls_from_q`, `expected_cls_limit`.
- On/off profile likelihood: `li_ma_z`, `onoff_profile_b`, `onoff_q`, `onoff_p_bi`, `onoff_z_bi`.
- Feldman-Cousins for a bounded Gaussian mean: `fc_gauss_acceptance`, `fc_gauss_interval`, `fc_gauss_interval_sigma`.
- Look-elsewhere corrections: `gross_vitells_p_global`, `trials_factor`, `sidak_p_global`.
- All 30 functions work with f32 and f64, allocate no memory, and work without the standard library.
- Bad input gives an `Error` and not a wrong number.

The full list for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

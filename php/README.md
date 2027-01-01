# ricemath-phys-stats for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations.

PHP 8.2 or later calls the same native statistics library through the FFI extension (`ext-ffi`).
The package has no other PHP dependency. The class `RiceMath\PhysStats\Stats` has one static method for each function of the C library.

## Install

The package is not on a package index. Use the files of this repository.

1. Copy the `php/` folder of this repository into your project.
2. Build the C library with cargo:

   ```sh
   cargo build --release -p ricemath-phys-stats-capi
   ```

   This makes `target/release/libricemath_phys_stats_capi.so` (`.dylib` on macOS, `ricemath_phys_stats_capi.dll` on Windows).
3. Tell Composer where the folder is. In the `composer.json` of your project:

   ```json
   {
       "repositories": [{"type": "path", "url": "php"}],
       "require": {"ricemath/phys-stats": "*"}
   }
   ```

   Then run `composer update`. Without Composer, use `require 'php/src/autoload.php';`.
4. Turn on FFI. In `php.ini` set `ffi.enable=1` for a command line program, or run `php -d ffi.enable=1 script.php`.

The package looks for the library in this order:

1. The file that the environment variable `RICEMATH_PHYS_STATS_LIB` names.
2. The folder `php/lib/` of the package. Put a copy of the library there.
3. The search of the system (for example `LD_LIBRARY_PATH`).

When no place works, the exception names each place that it tried.

### Web server

In a web server, `ffi.enable` has the default value `preload`. Then FFI works only in a preloaded script, not in a page request.
Use one of these ways:

- Set `ffi.enable=1` in the `php.ini` of the web server. Do this only when no user can run their own PHP code on that server, because FFI can call any native code.
- Or keep `ffi.enable=preload`. FFI then works only in a script that `opcache.preload` loads when the server starts. The package makes its FFI object with `FFI::cdef` at run time, so this way does not work for the package as it is. Then run the calculation in a command line script that the web server starts, or use the first way.

## Complete example

Save this as `example.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\PhysStats\Measured;
use RiceMath\PhysStats\PhysStatsException;
use RiceMath\PhysStats\Stats;

echo 'Normal upper tail at zero = ', Stats::normalSf(0.0), "\n";
[$p, $z] = Stats::discoveryPValue(10, 3.2);
printf("p = %.6e\nZ = %.4f\n", $p, $z);
[$low, $high] = Stats::fractionIntervalWilson(3, 10, 0.9);
printf("Wilson interval = %.4f to %.4f\n", $low, $high);
printf("Cash = %.4f\n", Stats::cash([3, 0, 12, 5], [2.5, 1.25, 9.0, 6.5]));
$result = Stats::asimovDiscoveryZU(new Measured(10.0, 1.0), new Measured(100.0, 5.0));
printf("Z = %.4f +- %.4f, note %d\n", $result->value, $result->stdDev, $result->note);
try {
    Stats::zFromP(-1.0);
} catch (PhysStatsException $error) {
    echo $error->kind->name, ': ', $error->field(), "\n";
}
```

Run it with:

```sh
RICEMATH_PHYS_STATS_LIB=target/release/libricemath_phys_stats_capi.so php -d ffi.enable=1 php/examples/example.php
```

It prints:

```output
Normal upper tail at zero = 0.5
p = 1.761888e-3
Z = 2.9179
Wilson interval = 0.1269 to 0.5583
Cash = -38.4492
Z = 0.9840 +- 0.0997, note 0
InvalidInput: p
```

## Errors

Every call either returns a value or throws `RiceMath\PhysStats\PhysStatsException`. No call returns a status code.
The exception has these fields:

- `kind`: a case of the enum `ErrorKind`: `Ok`, `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation`, `Unavailable`, or `Package`. `Package` means that the package found the fault: a bad argument (a negative count, a list of the wrong length) or a library that did not load.
- `position`: the one-based place of the input that the library blames, or 0.
- `detail`: the fields of the C error detail that were set: `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`. The methods `field()` and `reason()` give the two texts.
- `getMessage()`: the kind, the code, the field and the reason in one text.

The example above catches an invalid p-value and prints its kind and field.

## Numbers with a standard deviation

A call whose name ends in `U` takes `Measured` inputs and gives the result with its standard deviation.
`new Measured($value, $stdDev)` holds a number and its standard deviation, in the unit of the number.
`Measured::exact($value)` is a number with a standard deviation of 0. Count inputs stay plain integers.

A `MeasuredResult` has `value`, `stdDev` and `note`. The note is 0 when there is no warning.
When the note is not 0, the result is complete and valid, but the interval of plus or minus two standard deviations of one input leaves its range.
`noteKind()` is 1 for "near a limit" and 2 for "unavailable". `noteInput()` is the one-based place of that real input.
`noteText()` gives the note as text.

A call whose name ends in `Propagate` takes a list of values, a list of standard deviations and an optional matrix of correlations (a list of rows; `null` means independent inputs).
It gives a `Propagated` object: `result` (a `MeasuredResult`, or a list of them when the function has several results) and `gradient` (the partial derivatives; for several results, one row of inputs for each result, one after the other).
A negative standard deviation gives `BadStdDev`. A matrix that is not valid gives `BadCorrelation`.

## Types, units and names

Use `float` for real numbers and `int` for counts. Counts go from 0 to 4,294,967,295 in the package; the C library has smaller limits for each function (see the sections below).
A function with the end `F32` works in single precision (`float` in C). The other functions work in double precision.
Means are expected event counts. Probabilities and ratios have no unit. Significances are Gaussian standard deviations.
Several results are a list: `[$p, $z]`, `[$lower, $upper]`, and so on. A function that gives counts gives a list of integers.
A count ratio or hardness ratio limit may have no upper limit. The upper value is then `NAN`.
An array input (for example the counts of `cash`) is a PHP list. All lists of one call must have the same length.
Input names follow the mathematical notation; PHP changes underscores to camel case, for example `sigma_b` becomes `$sigmaB` and `mu_max` becomes `$muMax`.
The calls keep no state, so many requests can call them at the same time in different processes.

No C functions are excluded. The Rust-only batch functions are not part of the C library.
Not in this language: onoff_profile_b_batch, batch_kernel

## Functions

<!-- BEGIN GENERATED: tools/gen_php.py table -->

| Function | Inputs | Result |
| --- | --- | --- |
| `normalSf` | `z`: the distance from the middle, in standard deviations | The upper-tail probability, from 0 to 1 |
| `normalCdf` | `z`: the distance from the middle, in standard deviations | The lower-tail probability, from 0 to 1 |
| `zFromP` | `p`: the p-value (a probability) | The significance `z`, in standard deviations |
| `poissonPmf` | `n`: the number of events you counted; `mu`: the expected number of events | The probability of exactly `n` events, from 0 to 1 |
| `poissonCdf` | `n`: the number of events you counted; `mu`: the expected number of events | The probability of `n` events or fewer, from 0 to 1 |
| `poissonSf` | `n`: the number of events you counted; `mu`: the expected number of events | The probability of `n` events or more, from 0 to 1 |
| `upperLimit` | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The upper limit of the mean, as an expected count |
| `lowerLimit` | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The lower limit of the mean, as an expected count |
| `centralInterval` | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | A pair `[low, high]` of expected counts |
| `asimovDiscoveryZ` | `s`: the expected signal count; `b`: the expected background count | The expected discovery significance, in standard deviations |
| `asimovDiscoveryZUnc` | `s`: the expected signal count; `b`: the expected background count; `sigma_b`: the uncertainty of the background count | The expected discovery significance, in standard deviations |
| `asimovExclusionZ` | `s`: the expected signal count; `b`: the expected background count | The expected exclusion significance, in standard deviations |
| `discoveryPValue` | `n`: the number of events you counted; `b`: the expected background count | A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations |
| `lrDiscoveryZ` | `n`: the number of events you counted; `b`: the expected background count | The significance in standard deviations |
| `discoveryCount` | `b`: the expected background count; `z`: the significance you want, in standard deviations | The smallest whole count that reaches the significance |
| `clsValues` | `n`: the number of events you counted; `s`: the expected signal count; `b`: the expected background count | Three values `[CLs+b, CLb, CLs]` |
| `clsUpperLimit` | `n`: the number of events you counted; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The upper limit of the signal, as an expected count |
| `clsExpectedLimits` | `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | Five limits as expected counts, from the lowest band to the highest band, with the median in the middle |
| `fcAcceptance` | `mu`: the signal mean you test; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | A pair `[low, high]` of whole counts |
| `fcInterval` | `n`: the number of events you counted; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent); `step`: the spacing of the signal values to try; `mu_max`: the largest signal value to try | A pair `[low, high]` of signal values on the grid |
| `pValueFromQ` | `q`: the test statistic | A pair `[p, z]`: the p-value and the significance in standard deviations |
| `pValueQTilde` | `q`: the test statistic; `mu_over_sigma`: the tested signal divided by its spread | A pair `[p, z]`: the p-value and the significance in standard deviations |
| `clsFromQ` | `q`: the test statistic of the data; `q_asimov`: the test statistic of the Asimov data | CLs, a number from 0 to 1 |
| `expectedClsLimit` | `sigma`: the spread of the signal estimate; `cl`: the confidence level, as a fraction (0.9 means 90 percent); `n_sigma`: the band, in standard deviations from the median (0 is the median) | The expected limit, in the unit of `sigma` |
| `liMaZ` | `n_on`: the count in the signal region; `n_off`: the count in the control region; `alpha`: the ratio of the exposure of the signal region to that of the control region | The significance in standard deviations |
| `onoffProfileB` | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure; `s`: the fixed signal count | The fitted background in the signal region, as an expected count |
| `onoffQ` | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure; `s`: the signal count to test | The test statistic `q`, 0 or more |
| `fcGaussAcceptance` | `m`: the true mean; `cl`: the confidence level | a pair `[x1, x2]` of the same type, the lowest and the highest accepted value |
| `fcGaussInterval` | `x`: the measured value; `cl`: the confidence level | a pair `[lo, hi]` of the same type, in the units of the standard deviation |
| `fcGaussIntervalSigma` | `x`: the measured value; `sigma`: the standard deviation of the measurement; `cl`: the confidence level | a pair `[lo, hi]` of the same type, in the unit of `x` |
| `onoffPBi` | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure | type `T`, the p-value in 0 to 1 |
| `onoffZBi` | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure | type `T`, the significance in standard deviations |
| `grossVitellsPGlobal` | `q`: the test statistic of the peak; `n_ref`: the expected number of up-crossings at the level `q_ref`; `q_ref`: the reference level | The global p-value bound |
| `trialsFactor` | `q`: the test statistic of the peak; `n_ref`: the expected number of up-crossings at the level `q_ref`; `q_ref`: the reference level | The ratio of the global p-value to the local p-value |
| `sidakPGlobal` | `p_local`: the local p-value; `trials`: the number of independent trials | The global p-value, from 0 to 1 |
| `betaCdf` | `x`: a number from 0 to 1; `a`: the first shape, finite, above 0, at most 2,000,000; `b`: the second shape, finite, above 0, at most 2,000,000 | The regularized incomplete beta function, a number from 0 to 1 |
| `betaQuantile` | `p`: a probability, above 0 and below 1; `a`: the first shape, above 0, at most 2,000,000; `b`: the second shape, above 0, at most 2,000,000 | The smallest `x` of the float type with `beta_cdf(x, a, b) >= p` |
| `fractionIntervalBayes` | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1 | `[low, high]`, two numbers from 0 to 1 |
| `fractionMedianBayes` | `k`: the number of successes; `n`: the number of trials | The median, a number from 0 to 1 |
| `fractionIntervalExact` | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1 | `[low, high]`, two numbers from 0 to 1 |
| `fractionIntervalWilson` | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1 | `[low, high]`, two numbers from 0 to 1 |
| `countRatioInterval` | `cl`: the central confidence level, above 0 and below 1; `method`: `Exact`, `Wilson`, or `Bayes` with its two prior parameters | `(low, high)` for `(a / exposure_a) / (b / exposure_b)` |
| `hardnessRatioInterval` | none | `[low, high]`, two numbers from -1 to 1 |
| `cash` | `counts`: the observed counts per bin; `model`: the expected count per bin | `C = 2 sum (m - n ln m)`, no unit |
| `cstat` | `counts`: the observed counts per bin; `model`: the expected count per bin | A number, 0 or more |
| `cstatExpected` | `model`: the expected counts | `[mean, variance]`, two numbers |
| `wstat` | `on_counts`: the counts in the signal region; `off_counts`: the counts in the control region; `tau`: the control exposure divided by the signal exposure; `model_signal`: the expected signal per bin | A number, 0 or more |
| `errorKind` | see the C header |  |
| `errorKindName` | see the C header |  |
| `version` | see the C header |  |
| `noteText` | see the C header | Static zero-terminated text for a note; never null. |

<!-- END GENERATED: tools/gen_php.py table -->

<!-- BEGIN GENERATED: tools/gen_php.py sections -->

### normalSf

```php
Stats::normalSf(float $z): float
Stats::normalSfF32(float $z): float
Stats::normalSfU(Measured $z): MeasuredResult
Stats::normalSfPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::normalSfF32U(Measured $z): MeasuredResult
Stats::normalSfF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Uncertain form:** `normal_sf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `normal_sf`. The value is the same as the plain result. **Limits that give a warning:** an input range of z may be infinite, never NaN; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the complementary error function, so small tails stay exact.

**More detail:** The result is `Q(z) = 1 - Phi(z)`: the area under the standard [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) curve to the right of `z`. In particle physics a one-sided p-value `p` and a significance `Z` are linked by `p = Q(Z)`. For example, `Z = 5` gives `p = 2.87e-7`, and `z = 0` gives 0.5. The code computes `0.5 * erfc(z / sqrt 2)` with the complementary [error function](https://en.wikipedia.org/wiki/Error_function), so a far tail keeps its relative accuracy. An infinite `z` is allowed: positive infinity gives 0 and negative infinity gives 1.

**How it fits:** Use [normalCdf](#normalcdf) for the lower tail. Use [zFromP](#zfromp) to go back from a p-value to a significance. [pValueFromQ](#pvaluefromq) and [grossVitellsPGlobal](#grossvitellspglobal) use this tail.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/normal.md#normal_sf) (complete).

### normalCdf

```php
Stats::normalCdf(float $z): float
Stats::normalCdfF32(float $z): float
Stats::normalCdfU(Measured $z): MeasuredResult
Stats::normalCdfPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::normalCdfF32U(Measured $z): MeasuredResult
Stats::normalCdfF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Uncertain form:** `normal_cdf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `normal_cdf`. The value is the same as the plain result. **Limits that give a warning:** an input range of z may be infinite, never NaN; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the error function.

**More detail:** The result is `Phi(z)`: the area under the standard [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) curve to the left of `z`. It is 0.5 at `z = 0`, and `normal_cdf(-1)` is about 0.1587. The code computes `0.5 * erfc(-z / sqrt 2)` with the [error function](https://en.wikipedia.org/wiki/Error_function), so neither tail loses digits to a subtraction. For a small upper tail, call [normalSf](#normalsf) directly: `1 - normal_cdf(z)` loses small values. An infinite `z` gives 0 or 1.

**How it fits:** Use [normalSf](#normalsf) for the upper tail. Use [zFromP](#zfromp) to invert an upper-tail p-value. [clsExpectedLimits](#clsexpectedlimits) and [clsFromQ](#clsfromq) use this function inside.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/normal.md#normal_cdf) (complete).

### zFromP

```php
Stats::zFromP(float $p): float
Stats::zFromPF32(float $p): float
Stats::zFromPU(Measured $p): MeasuredResult
Stats::zFromPPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::zFromPF32U(Measured $p): MeasuredResult
Stats::zFromPF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Uncertain form:** `z_from_p_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `z_from_p`. The value is the same as the plain result. **Limits that give a warning:** an input range of MIN_POSITIVE <= p < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

**More detail:** The result is the significance `Z` that solves `Q(Z) = p`: the number of standard deviations that gives an upper-tail probability `p`. A p-value of 0.5 gives 0, and one above 0.5 gives a negative `Z` (not an error). For example, `p = 2.8665e-7` gives `Z = 5`. The code starts at `sqrt(-2 ln p)`, which is a bound from above, and then takes steps of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) on `ln Q(z) - ln p`. Because `ln Q` is concave, the steps fall steadily to the root, and the loop stops when a step no longer lowers `z` (at most 100 steps). The input `p` must be at least the smallest normal number of the type, so use `f64` for a very small p-value.

**How it fits:** This function inverts [normalSf](#normalsf). [discoveryPValue](#discoverypvalue) calls it to turn a Poisson p-value into a significance. Use [poissonSf](#poissonsf) first when you start from a count.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/normal.md#z_from_p) (complete).

### poissonPmf

```php
Stats::poissonPmf(int $n, float $mu): float
Stats::poissonPmfF32(int $n, float $mu): float
Stats::poissonPmfU(int $n, Measured $mu): MeasuredResult
Stats::poissonPmfPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::poissonPmfF32U(int $n, Measured $mu): MeasuredResult
Stats::poissonPmfF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Uncertain form:** `poisson_pmf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `poisson_pmf`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; mean mu in [0,10^7]; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It works in logarithms, so large counts do not overflow.

**More detail:** The result is `P(N = n) = mu^n exp(-mu) / n!`: the chance of exactly `n` events when the average is `mu`. For `n = 3` and `mu = 2` it is `8 exp(-2) / 6`, about 0.1804. At `mu = 0` only `n = 0` has a probability, and it is 1. The code does not use the textbook form, which loses digits for large counts. It uses a saddle-point form based on [Stirling's approximation](https://en.wikipedia.org/wiki/Stirling%27s_approximation) of the factorial, and its relative error stays near the rounding of one `exp`, also for `n = 10^6`. A probability below the smallest value of the type becomes 0 (not an error).

**How it fits:** Use [poissonCdf](#poissoncdf) for `n` events or fewer and [poissonSf](#poissonsf) for `n` events or more. The other Poisson functions of this library build on the same probabilities, for example [upperLimit](#upperlimit) and [clsValues](#clsvalues).

**Sources:** Loader (2000): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/poisson.md#poisson_pmf) (complete).

### poissonCdf

```php
Stats::poissonCdf(int $n, float $mu): float
Stats::poissonCdfF32(int $n, float $mu): float
Stats::poissonCdfU(int $n, Measured $mu): MeasuredResult
Stats::poissonCdfPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::poissonCdfF32U(int $n, Measured $mu): MeasuredResult
Stats::poissonCdfF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Uncertain form:** `poisson_cdf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `poisson_cdf`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; mean mu in [0,10^7]; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

**More detail:** The result is `P(N <= n)`: the chance of `n` events or fewer when the average is `mu`. The sum includes `n`. For `n = 2` and `mu = 3` it is `8.5 exp(-3)`, about 0.4232. The code adds terms outward from the largest term: the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise. At `mu = 0` it is 1.

**How it fits:** Use [poissonPmf](#poissonpmf) for exactly `n` events and [poissonSf](#poissonsf) for the upper tail. [clsValues](#clsvalues) uses this lower tail to build CLs.

**Sources:** Loader (2000): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/poisson.md#poisson_cdf) (complete).

### poissonSf

```php
Stats::poissonSf(int $n, float $mu): float
Stats::poissonSfF32(int $n, float $mu): float
Stats::poissonSfU(int $n, Measured $mu): MeasuredResult
Stats::poissonSfPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::poissonSfF32U(int $n, Measured $mu): MeasuredResult
Stats::poissonSfF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Uncertain form:** `poisson_sf_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `poisson_sf`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; mean mu in [0,10^7]; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

**More detail:** The result is `P(N >= n)`: the chance of `n` events or more when the average is `mu`. The sum includes `n`, so it is the p-value of an observed count `n`, and it is not `1 - poisson_cdf(n, mu)`. At `n = 0` it is 1. For `n = 1` and `mu = 1e-9` it is about `1e-9`, with all its digits. When `n` is above `mu`, the code sums the upper tail directly. Otherwise it subtracts the lower tail from 1.

**How it fits:** This is the p-value of a count. Use [zFromP](#zfromp) to turn it into a significance, or call [discoveryPValue](#discoverypvalue), which does both. Use [poissonCdf](#poissoncdf) for `n` events or fewer.

**Sources:** Loader (2000): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/poisson.md#poisson_sf) (complete).

### upperLimit

```php
Stats::upperLimit(int $n, float $cl): float
Stats::upperLimitF32(int $n, float $cl): float
Stats::upperLimitU(int $n, Measured $cl): MeasuredResult
Stats::upperLimitPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::upperLimitF32U(int $n, Measured $cl): MeasuredResult
Stats::upperLimitF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `upper_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `upper_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0 < cl < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

**More detail:** The result is the largest average `mu` that the count still allows: the value where the chance of `n` events or fewer falls to `1 - cl`. For `n = 0` and `cl = 0.9` it is `ln 10`, about 2.303. This is the classical (Neyman) limit in the form of Garwood. It equals half of a [chi-squared](https://en.wikipedia.org/wiki/Chi-squared_distribution) quantile with `2n + 2` degrees of freedom. The code finds the root by doubling the upper end of a bracket and then halving the bracket. There is no background in this model, so do not subtract one from `n`.

**How it fits:** Use [lowerLimit](#lowerlimit) for a floor and [centralInterval](#centralinterval) for both ends. With a known background, use [clsUpperLimit](#clsupperlimit) or [fcInterval](#fcinterval) instead.

**Sources:** Garwood (1936): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/limits.md#upper_limit) (complete).

### lowerLimit

```php
Stats::lowerLimit(int $n, float $cl): float
Stats::lowerLimitF32(int $n, float $cl): float
Stats::lowerLimitU(int $n, Measured $cl): MeasuredResult
Stats::lowerLimitPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::lowerLimitF32U(int $n, Measured $cl): MeasuredResult
Stats::lowerLimitF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `lower_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `lower_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0 < cl < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

**More detail:** The result is the smallest average `mu` that the count still allows: the value where the chance of `n` events or more falls to `1 - cl`. For `n = 1` and `cl = 0.9` it is `-ln 0.9`, about 0.1054. For `n = 0` the lower limit is 0. This is the classical lower limit of the Poisson mean, with no background. Give `cl` as a fraction, not a percentage.

**How it fits:** Use [upperLimit](#upperlimit) for a ceiling and [centralInterval](#centralinterval) for both ends. With a known background, use [fcInterval](#fcinterval).

**Sources:** Garwood (1936): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/limits.md#lower_limit) (complete).

### centralInterval

```php
Stats::centralInterval(int $n, float $cl): array
Stats::centralIntervalF32(int $n, float $cl): array
Stats::centralIntervalU(int $n, Measured $cl): array
Stats::centralIntervalPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::centralIntervalF32U(int $n, Measured $cl): array
Stats::centralIntervalF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `central_interval_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `central_interval`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0 < cl < 1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It puts half of the missing probability in each tail.

**More detail:** The result `[low, high]` is the central [confidence interval](https://en.wikipedia.org/wiki/Confidence_interval) of the Poisson mean. It puts `(1 - cl) / 2` of the probability in each tail, so the two ends are not the one-sided limits at the same `cl`. For `n = 0` and `cl = 0.9` it is `[0, ln 20]`, with `ln 20` about 2.996. The two ends come from the same root search as [upperLimit](#upperlimit) and [lowerLimit](#lowerlimit), run at the smaller tail probability. There is no background in this model.

**How it fits:** Use [upperLimit](#upperlimit) or [lowerLimit](#lowerlimit) when you need only one side. With a known background, use [fcInterval](#fcinterval).

**Sources:** Garwood (1936): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/limits.md#central_interval) (complete).

### asimovDiscoveryZ

```php
Stats::asimovDiscoveryZ(float $s, float $b): float
Stats::asimovDiscoveryZF32(float $s, float $b): float
Stats::asimovDiscoveryZU(Measured $s, Measured $b): MeasuredResult
Stats::asimovDiscoveryZPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::asimovDiscoveryZF32U(Measured $s, Measured $b): MeasuredResult
Stats::asimovDiscoveryZF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Uncertain form:** `asimov_discovery_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `asimov_discovery_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite s>=0, b>0; finite s/b and output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the Asimov data set in the profile likelihood ratio.

**More detail:** The result is the median significance that a search gives when the signal `s` is really there over a known background `b`. The formula is `Z0 = sqrt(2 b h(s / b))` with `h(x) = (1 + x) ln(1 + x) - x`. It comes from the [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test) evaluated on the Asimov data set, so no trial experiments are needed. For `s = 1` and `b = 1` it is about 0.879, and for `s = 0` it is 0. The code uses a series for `h` when `s / b` is small, so the result keeps its digits.

**How it fits:** Use [asimovDiscoveryZUnc](#asimovdiscoveryzunc) when the background is uncertain. Use [asimovExclusionZ](#asimovexclusionz) to plan a limit. After you have data, use [discoveryPValue](#discoverypvalue).

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asimov.md#asimov_discovery_z) (complete).

### asimovDiscoveryZUnc

```php
Stats::asimovDiscoveryZUnc(float $s, float $b, float $sigmaB): float
Stats::asimovDiscoveryZUncF32(float $s, float $b, float $sigmaB): float
Stats::asimovDiscoveryZUncU(Measured $s, Measured $b, Measured $sigmaB): MeasuredResult
Stats::asimovDiscoveryZUncPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::asimovDiscoveryZUncF32U(Measured $s, Measured $b, Measured $sigmaB): MeasuredResult
Stats::asimovDiscoveryZUncF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.
- `sigma_b`: the uncertainty of the background count. No unit. A finite number, 0 or more.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `asimov_discovery_z_unc_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `asimov_discovery_z_unc`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite s>=0, b>0, sigma_b>=0; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

**More detail:** The background is no longer known exactly: it has an uncertainty `sigma_b`, in event counts. The code treats it as a second, side measurement and profiles the likelihood, which gives `Z0 = sqrt(2 ((s + b) ln(1 + A) - C ln(1 + B)))`. Here `D = b^2 + (s + b) sigma_b^2`, `A = s b / D`, `B = sigma_b^2 s / (b (b + sigma_b^2))` and `C = b^2 / sigma_b^2`. For `s = 5`, `b = 10` and `sigma_b = 1` the result is about 1.393. When `sigma_b` is 0, the result equals [asimovDiscoveryZ](#asimovdiscoveryz) bit for bit. Give the uncertainty itself, not its square and not a fraction of `b`.

**How it fits:** This function extends [asimovDiscoveryZ](#asimovdiscoveryz) to an uncertain background. Compare with [asimovExclusionZ](#asimovexclusionz) for planning a limit.

**Sources:** Cowan et al. (2011): no locator yet; not read; Cowan (2012): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asimov.md#asimov_discovery_z_unc) (complete).

### asimovExclusionZ

```php
Stats::asimovExclusionZ(float $s, float $b): float
Stats::asimovExclusionZF32(float $s, float $b): float
Stats::asimovExclusionZU(Measured $s, Measured $b): MeasuredResult
Stats::asimovExclusionZPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::asimovExclusionZF32U(Measured $s, Measured $b): MeasuredResult
Stats::asimovExclusionZF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Uncertain form:** `asimov_exclusion_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `asimov_exclusion_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite s>=0, b>0; finite s/b and output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the Asimov data set in the profile likelihood ratio.

**More detail:** The result is the median significance with which the experiment would rule out the signal `s`, when only the background `b` is present. The formula is `Z1 = sqrt(-2 b g(s / b))` with `g(x) = ln(1 + x) - x`. It uses the Asimov data set, which is the data set that equals the expected counts, in place of many trial experiments. For `s = 0` the result is 0, and for `s = 0.5` and `b = 1` it is about 0.435. A larger value means that the experiment excludes `s` more strongly.

**How it fits:** Use [asimovDiscoveryZ](#asimovdiscoveryz) to plan a discovery instead. For the expected limit as a signal size, use [clsExpectedLimits](#clsexpectedlimits).

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asimov.md#asimov_exclusion_z) (complete).

### discoveryPValue

```php
Stats::discoveryPValue(int $n, float $b): array
Stats::discoveryPValueF32(int $n, float $b): array
Stats::discoveryPValueU(int $n, Measured $b): array
Stats::discoveryPValuePropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::discoveryPValueF32U(int $n, Measured $b): array
Stats::discoveryPValueF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Uncertain form:** `discovery_p_value_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `discovery_p_value`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer 1<=n<=10^6; 0<b<=10^7; MIN_POSITIVE<=p<1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

**More detail:** The p-value is `P(N >= n; b)`: the exact Poisson upper tail for the background `b`. The significance is `Z = Phi^-1(1 - p)`, the number of standard deviations with the same one-sided tail. For 10 events over a background of 3.2, the p-value is about 0.001762 and the significance is about 2.918. A count of 0 is not accepted here, so use [poissonSf](#poissonsf) for that tail. With `f32`, a tail below the smallest normal number gives `Error::NoValue` and not a significance; use `f64` for such tails.

**How it fits:** This function calls [poissonSf](#poissonsf) and [zFromP](#zfromp) for you. Use [lrDiscoveryZ](#lrdiscoveryz) for a smooth likelihood-ratio significance, and [discoveryCount](#discoverycount) to plan how many events you need.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/counting.md#discovery_p_value) (complete).

### lrDiscoveryZ

```php
Stats::lrDiscoveryZ(int $n, float $b): float
Stats::lrDiscoveryZF32(int $n, float $b): float
Stats::lrDiscoveryZU(int $n, Measured $b): MeasuredResult
Stats::lrDiscoveryZPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::lrDiscoveryZF32U(int $n, Measured $b): MeasuredResult
Stats::lrDiscoveryZF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `lr_discovery_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `lr_discovery_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0<b<=10^7; finite excess ratio and output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the signed square root of the likelihood ratio test statistic.

**More detail:** The result is the signed square root of the likelihood-ratio statistic `q0 = 2 (n ln(n / b) - n + b)`. It is positive for an excess (`n` above `b`), 0 when `n = b`, and negative for a deficit. For `n = 0` it is `-sqrt(2 b)`: for `b = 2` that is -2. It changes smoothly with `n`, but it is an approximation of the exact Poisson tail. For a small count, [discoveryPValue](#discoverypvalue) is the exact answer. The [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test) compares the best fit with the background-only model.

**How it fits:** Use [discoveryPValue](#discoverypvalue) for the exact Poisson tail. The expected value of this statistic for a planned signal is [asimovDiscoveryZ](#asimovdiscoveryz).

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/counting.md#lr_discovery_z) (complete).

### discoveryCount

```php
Stats::discoveryCount(float $b, float $z): int
Stats::discoveryCountF32(float $b, float $z): int
```

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Uncertain form:** `discovery_count` takes plain numbers only. It has no uncertain form.

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

**More detail:** The result is the smallest whole count `n` of at least 1 with `P(N >= n; b) <= Q(z)`, where `Q(z)` is the upper tail of the [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution). For a background of 1 and a significance of 5, the answer is 10. The code finds it by doubling a bound and then halving the bracket, with whole numbers only. The function fails with `NoValue` when the count would pass 1,000,000.

**How it fits:** This is the planning counterpart of [discoveryPValue](#discoverypvalue): that function judges a count, and this one tells you the count you need. For a planned signal size, see [asimovDiscoveryZ](#asimovdiscoveryz).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/counting.md#discovery_count) (complete).

### clsValues

```php
Stats::clsValues(int $n, float $s, float $b): array
Stats::clsValuesF32(int $n, float $s, float $b): array
Stats::clsValuesU(int $n, Measured $s, Measured $b): array
Stats::clsValuesPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::clsValuesF32U(int $n, Measured $s, Measured $b): array
Stats::clsValuesF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- The sum `s + b` must also be at most 10,000,000.

**Result:** Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `CLb` is too small for the type (`Error::NoValue`).

**Uncertain form:** `cls_values_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_values`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; s,b>=0; s+b<=10^7; CDF(n,b)>=MIN_POSITIVE; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It takes Poisson lower-tail sums and divides them.

**More detail:** The three results are `CLs+b = P(N <= n; s + b)`, `CLb = P(N <= n; b)` and `CLs = CLs+b / CLb`. They are lower-tail probabilities of a [Poisson distribution](https://en.wikipedia.org/wiki/Poisson_distribution), and the ratio `CLs` is the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)). Dividing by `CLb` keeps you from excluding a signal only because the data fluctuated low. A small `CLs` means that the data does not fit the signal `s`. With zero signal, `CLs` is 1. The output order is `[CLs+b, CLb, CLs]`.

**How it fits:** Use [clsUpperLimit](#clsupperlimit) to solve for the signal that gives a chosen `CLs`. [discoveryPValue](#discoverypvalue) uses the upper tail and is for discovery, not exclusion.

**Sources:** Read (2002): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cls.md#cls_values) (complete).

### clsUpperLimit

```php
Stats::clsUpperLimit(int $n, float $b, float $cl): float
Stats::clsUpperLimitF32(int $n, float $b, float $cl): float
Stats::clsUpperLimitU(int $n, Measured $b, Measured $cl): MeasuredResult
Stats::clsUpperLimitPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::clsUpperLimitF32U(int $n, Measured $b, Measured $cl): MeasuredResult
Stats::clsUpperLimitF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**Ada:** `Counting.Cls_Upper_Limit` for plain inputs; `Uncertain.Cls_Upper_Limit` for measured inputs, with optional correlation and gradients. See the [Ada CLs guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/ada/README.md).

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the signal, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the search for the root fails (`Error::NoValue`).

**Uncertain form:** `cls_upper_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_upper_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; CDF(n,b)>=MIN_POSITIVE; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

**More detail:** The result is the signal `s_up` that solves `CLs(s_up) = 1 - cl`, that is `P(N <= n; s_up + b) / P(N <= n; b) = 1 - cl`. It is the upper limit of the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)) for a count `n` over a known background `b`. For `n = 0`, `b = 2` and `cl = 0.5` it is `ln 2`. The code finds the root with a bracketing search that doubles the upper end and then halves the bracket. Give `cl` as a fraction, not a percentage and not `1 - cl`.

**How it fits:** Use [clsValues](#clsvalues) to test one signal value. Use [clsExpectedLimits](#clsexpectedlimits) to see the limits that you expect with no signal. With no background in the model, [upperLimit](#upperlimit) is the classical choice.

**Sources:** Read (2002): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cls.md#cls_upper_limit) (complete).

### clsExpectedLimits

```php
Stats::clsExpectedLimits(float $b, float $cl): array
Stats::clsExpectedLimitsF32(float $b, float $cl): array
Stats::clsExpectedLimitsU(Measured $b, Measured $cl): array
Stats::clsExpectedLimitsPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::clsExpectedLimitsF32U(Measured $b, Measured $cl): array
Stats::clsExpectedLimitsF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**Ada:** `Counting.Cls_Expected_Limits` for plain inputs; `Uncertain.Cls_Expected_Limits` for measured inputs, with optional correlation and gradients. See the [Ada CLs guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/ada/README.md).

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).

**Uncertain form:** `cls_expected_limits_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_expected_limits`. The value is the same as the plain result. **Limits that give a warning:** an input range of 0<b<=10^7; 0<cl<1; quantile counts <=10^6; valid component limits; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

**More detail:** The five results are the limits that [clsUpperLimit](#clsupperlimit) gives at five background-only counts. Those counts are the quantiles of the background-only Poisson distribution at the normal probabilities `Phi(-2)`, `Phi(-1)`, 0.5, `Phi(1)` and `Phi(2)`. So the five numbers run from the minus-two-sigma band to the plus-two-sigma band, and the median is third. Counts are whole numbers, so neighbouring limits can be equal. For `b = 0.001` and `cl = 0.5`, all five are `ln 2`. This is the usual "expected band" of a limit plot, from the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)).

**How it fits:** Use [clsUpperLimit](#clsupperlimit) when you have a real count. For the same bands from the large-sample formulas, use [expectedClsLimit](#expectedclslimit).

**Sources:** Read (2002): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cls.md#cls_expected_limits) (complete).

### fcAcceptance

```php
Stats::fcAcceptance(float $mu, float $b, float $cl): array
Stats::fcAcceptanceF32(float $mu, float $b, float $cl): array
```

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

**How it fits:** [fcInterval](#fcinterval) calls this function for each signal value of a grid. Compare with [centralInterval](#centralinterval), which has no background.

**Sources:** Feldman and Cousins (1998): Section IV, Eq. (4.1), p. 8; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_poisson.md#fc_acceptance) (complete).

### fcInterval

```php
Stats::fcInterval(int $n, float $b, float $cl, float $step, float $muMax): array
Stats::fcIntervalF32(int $n, float $b, float $cl, float $step, float $muMax): array
Stats::fcIntervalU(int $n, Measured $b, Measured $cl, Measured $step, Measured $muMax): array
Stats::fcIntervalPropagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::fcIntervalF32U(int $n, Measured $b, Measured $cl, Measured $step, Measured $muMax): array
Stats::fcIntervalF32Propagate(int $n, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `step`: the spacing of the signal values to try. A finite number above 0.
- `mu_max`: the largest signal value to try. A finite number, 0 or more. `mu_max / step` must be at most 1,000,000.

**Result:** A pair `[low, high]` of signal values on the grid.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `fc_interval_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `fc_interval`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; step>0; mu_max>=0; mu_max/step<=10^6; each grid mu+b<=10^7; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

**More detail:** The result is the first and the last grid value `k * step` whose acceptance interval holds your count `n`. This is the <abbr title="A method that ranks counts by a likelihood ratio to build a confidence interval.">Feldman-Cousins</abbr> confidence interval for a signal over a known background. It is never empty and never negative. For `n = 0`, `b = 0`, `cl = 0.9`, `step = 0.01` and `mu_max = 10.005`, the upper end is 2.43, which is the 243rd step. The answer is a grid value, so it is only as fine as `step`: choose a small step. Choose `mu_max` above the interval, or the function gives `NoValue`.

**How it fits:** This function calls [fcAcceptance](#fcacceptance) at each grid value. The CLs choice for the same task is [clsUpperLimit](#clsupperlimit). With no background, use [centralInterval](#centralinterval).

**Sources:** Feldman and Cousins (1998): Section IV, Eq. (4.1), p. 8; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_poisson.md#fc_interval) (complete).

### pValueFromQ

```php
Stats::pValueFromQ(float $q): array
Stats::pValueFromQF32(float $q): array
Stats::pValueFromQU(Measured $q): array
Stats::pValueFromQPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::pValueFromQF32U(Measured $q): array
Stats::pValueFromQF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `p_value_from_q_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `p_value_from_q`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q>=0; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

**More detail:** In the large-sample limit, the test statistic `q` for one parameter follows a half chi-squared law (see [Wilks' theorem](https://en.wikipedia.org/wiki/Wilks%27_theorem)). So the significance is `z = sqrt(q)` and the p-value is `p = 1 - Phi(z)`. For `q = 0` it gives `p = 0.5` and `z = 0`. A p-value that is too small for the type becomes 0 (not an error).

**How it fits:** Take `q` from your fit program, or from [onoffQ](#onoffq) for an on/off problem. For a limit with a boundary at zero signal use [pValueQTilde](#pvalueqtilde). The Gaussian tail is [normalSf](#normalsf).

**Sources:** Cowan et al. (2011): Eqs. (52), (53), p. 15; Eqs. (59), (60), p. 16; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#p_value_from_q) (complete).

### pValueQTilde

```php
Stats::pValueQTilde(float $q, float $muOverSigma): array
Stats::pValueQTildeF32(float $q, float $muOverSigma): array
Stats::pValueQTildeU(Measured $q, Measured $muOverSigma): array
Stats::pValueQTildePropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::pValueQTildeF32U(Measured $q, Measured $muOverSigma): array
Stats::pValueQTildeF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `p_value_q_tilde_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `p_value_q_tilde`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q>=0, m=mu_over_sigma>0; finite z; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the asymptotic formula with a boundary at zero signal.

**More detail:** The statistic `q~` is for a limit when the signal cannot be negative. With `m = mu_over_sigma`, the significance is `z = sqrt(q)` when `q <= m^2`, and `z = (q + m^2) / (2 m)` above that. The p-value is `p = 1 - Phi(z)`. For `q = 3` and `m = 1`, `z = 2`. The boundary at zero changes the shape of the distribution of the statistic, which is why the formula has two parts. It follows from the large-sample [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).

**How it fits:** Use [pValueFromQ](#pvaluefromq) when there is no boundary. For CLs from these statistics, use [clsFromQ](#clsfromq).

**Sources:** Cowan et al. (2011): Eqs. (66), (67), (68), p. 17; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#p_value_q_tilde) (complete).

### clsFromQ

```php
Stats::clsFromQ(float $q, float $qAsimov): float
Stats::clsFromQF32(float $q, float $qAsimov): float
Stats::clsFromQU(Measured $q, Measured $qAsimov): MeasuredResult
Stats::clsFromQPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::clsFromQF32U(Measured $q, Measured $qAsimov): MeasuredResult
Stats::clsFromQF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `cls_from_q_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `cls_from_q`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q,q_asimov>=0; Phi(sqrt(q_asimov)-sqrt(q))>=MIN_POSITIVE; finite ratio; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

**More detail:** The result is `CLs = (1 - Phi(sqrt q)) / Phi(sqrt q_asimov - sqrt q)`: the upper tail for your data divided by the background-only part. The statistic `q_asimov` comes from the Asimov data set, which is the data set that equals the expected counts, so no trial experiments are needed. For `q = 0` and `q_asimov = 0` the result is 1. The function gives `NoValue` when the denominator is below the smallest normal number of the type. It uses the [CLs method](https://en.wikipedia.org/wiki/CLs_method_(particle_physics)) in its large-sample form.

**How it fits:** This is the large-sample counterpart of [clsValues](#clsvalues), which works from counts. Use [expectedClsLimit](#expectedclslimit) for the limit that you expect.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#cls_from_q) (complete).

### expectedClsLimit

```php
Stats::expectedClsLimit(float $sigma, float $cl, float $nSigma): float
Stats::expectedClsLimitF32(float $sigma, float $cl, float $nSigma): float
Stats::expectedClsLimitU(Measured $sigma, Measured $cl, Measured $nSigma): MeasuredResult
Stats::expectedClsLimitPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::expectedClsLimitF32U(Measured $sigma, Measured $cl, Measured $nSigma): MeasuredResult
Stats::expectedClsLimitF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).

**Uncertain form:** `expected_cls_limit_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `expected_cls_limit`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite sigma>0, 0<cl<1, finite n_sigma; MIN_POSITIVE<=(1-cl)*Phi(n_sigma)<1; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

**More detail:** The result is `sigma * (Phi^-1(1 - (1 - cl) * Phi(n_sigma)) + n_sigma)`. Here `sigma` is the spread of the signal estimate and `n_sigma` is the band: 0 for the median, and for example 1 or -1 for the one-sigma bands. For `sigma = 1`, `cl = 0.5` and `n_sigma = 0`, the result equals `z_from_p(0.25)`. The result has the unit of `sigma`. It is a closed formula, so it needs no root search.

**How it fits:** This is the large-sample counterpart of [clsExpectedLimits](#clsexpectedlimits), which works from counts. For the observed ratio, use [clsFromQ](#clsfromq). The inverse normal tail is [zFromP](#zfromp).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/asymptotic.md#expected_cls_limit) (complete).

### liMaZ

```php
Stats::liMaZ(int $nOn, int $nOff, float $alpha): float
Stats::liMaZF32(int $nOn, int $nOff, float $alpha): float
Stats::liMaZU(int $nOn, int $nOff, Measured $alpha): MeasuredResult
Stats::liMaZPropagate(int $nOn, int $nOff, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::liMaZF32U(int $nOn, int $nOff, Measured $alpha): MeasuredResult
Stats::liMaZF32Propagate(int $nOn, int $nOff, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `li_ma_z_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `li_ma_z`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n_on,n_off in [0,10^6]; finite alpha>0; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It uses the signed square root of the likelihood ratio (equation 17 of Li and Ma).

**More detail:** The result is the signed significance of Li and Ma for an on/off measurement. You count `n_on` events in a region that holds the source and `n_off` events in a region of background only. The parameter `alpha` is the ratio of the on exposure to the off exposure, so the expected background in the on region is `alpha` times the off count. The result is the signed square root of a [likelihood-ratio](https://en.wikipedia.org/wiki/Likelihood-ratio_test) statistic. It is negative for a deficit, and 0 when both counts are 0. It was made for [gamma-ray astronomy](https://en.wikipedia.org/wiki/Gamma-ray_astronomy), and the formula keeps its digits for large counts.

**How it fits:** To test a chosen signal size instead of zero, use [onoffQ](#onoffq), which needs `tau = 1 / alpha`. The fitted background comes from [onoffProfileB](#onoffprofileb).

**Sources:** Li and Ma (1983): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#li_ma_z) (complete).

### onoffProfileB

```php
Stats::onoffProfileB(int $nOn, int $nOff, float $tau, float $s): float
Stats::onoffProfileBF32(int $nOn, int $nOff, float $tau, float $s): float
Stats::onoffProfileBU(int $nOn, int $nOff, Measured $tau, Measured $s): MeasuredResult
Stats::onoffProfileBPropagate(int $nOn, int $nOff, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::onoffProfileBF32U(int $nOn, int $nOff, Measured $tau, Measured $s): MeasuredResult
Stats::onoffProfileBF32Propagate(int $nOn, int $nOff, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the fixed signal count. No unit. A finite number, 0 or more.

**Result:** The fitted background in the signal region, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Uncertain form:** `onoff_profile_b_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `onoff_profile_b`. The value is the same as the plain result. **Limits that give a warning:** an input range of integer n_on,n_off in [0,10^6]; finite tau>0, s>=0; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It solves a quadratic equation in closed form.

**More detail:** The model is `n_on ~ Poisson(s + b)` and `n_off ~ Poisson(tau b)`. For a fixed signal `s`, the best background `b` is the non-negative root of `(1 + tau) b^2 + ((1 + tau) s - N) b - n_off s = 0`, with `N = n_on + n_off`. The code uses the stable branch of the [quadratic formula](https://en.wikipedia.org/wiki/Quadratic_formula), so neither branch loses digits to a subtraction. For `n_on = 10`, `n_off = 20`, `tau = 2` and `s = 0` the result is 10, which is `n_off / tau`. Do not pass `alpha` from [liMaZ](#limaz) here: `tau = 1 / alpha`. This step is the "profile" of a [profile likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Profile_likelihood).

**How it fits:** [onoffQ](#onoffq) calls this function. For many inputs at once, use [onoffProfileBBatch](#onoffprofilebbatch).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_profile_b) (complete).

### onoffQ

```php
Stats::onoffQ(int $nOn, int $nOff, float $tau, float $s): float
Stats::onoffQF32(int $nOn, int $nOff, float $tau, float $s): float
Stats::onoffQU(int $nOn, int $nOff, Measured $tau, Measured $s): MeasuredResult
Stats::onoffQPropagate(int $nOn, int $nOff, array $value, array $stdDev, ?array $corr = null): Propagated
Stats::onoffQF32U(int $nOn, int $nOff, Measured $tau, Measured $s): MeasuredResult
Stats::onoffQF32Propagate(int $nOn, int $nOff, array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the signal count to test. No unit. A finite number, 0 or more.

**Result:** The test statistic `q`, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Uncertain form:** `onoff_q_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `onoff_q`. The value is the same as the plain result. **Limits that give a warning:** an input range of same limits as onoff_profile_b; positive expected counts for nonzero observed counts; finite output; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It compares the likelihood at the fitted background with the best fit.

**More detail:** The result is the profile likelihood-ratio statistic `q(s) = 2 (e_on h(n_on / e_on - 1) + e_off h(n_off / e_off - 1))`, with `h(x) = (1 + x) ln(1 + x) - x`. Here `e_on = s + b` and `e_off = tau b`, and `b` is the fitted background of [onoffProfileB](#onoffprofileb). The statistic is 0 at the best-fit signal: for `n_on = 40`, `n_off = 100` and `tau = 4`, the value at `s = 15` is 0. The statistic is never negative, and it has no sign. A larger value means that the data fits `s` worse. It is the [profile likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Profile_likelihood) form of the [likelihood-ratio test](https://en.wikipedia.org/wiki/Likelihood-ratio_test).

**How it fits:** This function calls [onoffProfileB](#onoffprofileb). Turn the result into a p-value with [pValueFromQ](#pvaluefromq). At zero signal, [liMaZ](#limaz) gives the signed root.

**Sources:** Cowan et al. (2011): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_q) (complete).

### fcGaussAcceptance

```php
Stats::fcGaussAcceptance(float $m, float $cl): array
Stats::fcGaussAcceptanceF32(float $m, float $cl): array
```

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

**How it fits:** Use [fcGaussInterval](#fcgaussinterval), which inverts these ranges, to get the interval of the mean. [fcAcceptance](#fcacceptance) is the Poisson counterpart.

**Sources:** Feldman and Cousins (1998): Eqs. (4.2), (4.3), p. 9; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_gauss.md#fc_gauss_acceptance) (complete).

### fcGaussInterval

```php
Stats::fcGaussInterval(float $x, float $cl): array
Stats::fcGaussIntervalF32(float $x, float $cl): array
```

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

**How it fits:** [fcGaussAcceptance](#fcgaussacceptance) gives the ranges that this function inverts. For a value with a standard deviation other than 1 use [fcGaussIntervalSigma](#fcgaussintervalsigma). [fcInterval](#fcinterval) is the Poisson form.

**Sources:** Feldman and Cousins (1998): Eqs. (4.2), (4.3), p. 9; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_gauss.md#fc_gauss_interval) (complete).

### fcGaussIntervalSigma

```php
Stats::fcGaussIntervalSigma(float $x, float $sigma, float $cl): array
Stats::fcGaussIntervalSigmaF32(float $x, float $sigma, float $cl): array
```

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fcGaussInterval](#fcgaussinterval) (`Error::NoValue`).

**Example:**

```rust
use ricemath_phys_stats::fc_gauss_interval_sigma;
let r = fc_gauss_interval_sigma(2.0_f64, 2.0, 0.9)?;
```

It gives `[0.0, 5.289707253902945]`. The result is `sigma` times the interval of `x / sigma`.

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

**How it fits:** This is a scaled form of [fcGaussInterval](#fcgaussinterval).

**Sources:** Feldman and Cousins (1998): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fc_gauss.md#fc_gauss_interval_sigma) (complete).

### onoffPBi

```php
Stats::onoffPBi(int $nOn, int $nOff, float $tau): float
Stats::onoffPBiF32(int $nOn, int $nOff, float $tau): float
```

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

**How it fits:** [onoffZBi](#onoffzbi) turns this p-value into a significance. [liMaZ](#limaz) is the profile-likelihood counterpart.

**Sources:** Cousins et al. (2008): Eqs. (13), (14), p. 7; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_p_bi) (complete).

### onoffZBi

```php
Stats::onoffZBi(int $nOn, int $nOff, float $tau): float
Stats::onoffZBiF32(int $nOn, int $nOff, float $tau): float
```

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

**Method:** It calls [onoffPBi](#onoffpbi) and converts the p-value with the normal quantile.

**How it fits:** This function calls [onoffPBi](#onoffpbi). Compare [liMaZ](#limaz).

**Languages for the five functions from `onoff_p_bi` to `fc_gauss_interval_sigma`:** Rust, C and the languages over it, Go (`OnoffPBi`, `OnoffZBi`, `FcGaussAcceptance`, `FcGaussInterval`, `FcGaussIntervalSigma`) and Ada (package `Z_Bi_Fc_Gauss`). The first two (`onoff_p_bi`, `onoff_z_bi`) are also in Excel XLL as `PHYSSTATS.ONOFF_P_BI` and `PHYSSTATS.ONOFF_Z_BI`; the three `fc_gauss` functions are not in Excel XLL, because the add-in does not offer them yet. WebAssembly and JavaScript (`onoffPBi`, `onoffZBi`, `fcGaussAcceptance`, `fcGaussInterval`, `fcGaussIntervalSigma`) and the Excel add-in (`PHYSSTATS.ONOFF_P_BI`, `PHYSSTATS.ONOFF_Z_BI`, `PHYSSTATS.FC_GAUSS_ACCEPTANCE`, `PHYSSTATS.FC_GAUSS_INTERVAL`, `PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA`). The Excel XLL does not have them yet: it is a separate C binding that this change did not touch. Excel XLL exposes `PHYSSTATS.FC_GAUSS_ACCEPTANCE`, `PHYSSTATS.FC_GAUSS_INTERVAL` and `PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA`; each spills two endpoint cells.

**Sources:** Cousins et al. (2008): Eqs. (13), (14), p. 7; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/onoff.md#onoff_z_bi) (complete).

### grossVitellsPGlobal

```php
Stats::grossVitellsPGlobal(float $q, float $nRef, float $qRef): float
Stats::grossVitellsPGlobalF32(float $q, float $nRef, float $qRef): float
Stats::grossVitellsPGlobalU(Measured $q, Measured $nRef, Measured $qRef): MeasuredResult
Stats::grossVitellsPGlobalPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::grossVitellsPGlobalF32U(Measured $q, Measured $nRef, Measured $qRef): MeasuredResult
Stats::grossVitellsPGlobalF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Uncertain form:** `gross_vitells_p_global_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `gross_vitells_p_global`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite q,n_ref,q_ref>=0; finite up-crossing term; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

**More detail:** The result is `Q(sqrt q) + n_ref exp(-(q - q_ref) / 2)`. The first term is the local p-value. The second term covers the other places in the search range where the statistic could cross the level `q`; `n_ref` is the expected number of up-crossings at the level `q_ref`. With `n_ref = 0` the bound is the local p-value: for `q = 1` it is 0.1587. The value is not cut at 1. This is the correction for the [look-elsewhere effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect) by Gross and Vitells, for one parameter.

**How it fits:** [trialsFactor](#trialsfactor) divides this bound by the local p-value. For a known number of independent trials, use [sidakPGlobal](#sidakpglobal). Take `q` from a fit, or from [onoffQ](#onoffq).

**Sources:** Gross and Vitells (2010): Eq. (5), p. 3; read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/lee.md#gross_vitells_p_global) (complete).

### trialsFactor

```php
Stats::trialsFactor(float $q, float $nRef, float $qRef): float
Stats::trialsFactorF32(float $q, float $nRef, float $qRef): float
Stats::trialsFactorU(Measured $q, Measured $nRef, Measured $qRef): MeasuredResult
Stats::trialsFactorPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::trialsFactorF32U(Measured $q, Measured $nRef, Measured $qRef): MeasuredResult
Stats::trialsFactorF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the local p-value is too small for the type (`Error::NoValue`).

**Uncertain form:** `trials_factor_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `trials_factor`. The value is the same as the plain result. **Limits that give a warning:** an input range of same as gross_vitells_p_global; Q(sqrt(q))>=MIN_POSITIVE; finite ratio; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It divides `gross_vitells_p_global` by the local p-value.

**More detail:** The result is `p_global / p_local`, with `p_global` from [grossVitellsPGlobal](#grossvitellspglobal). It tells you how much the search range inflates the p-value. It is 1 when `n_ref = 0`, and it is at least 1 for valid inputs. If the local p-value is below the smallest normal number of the type, the function gives `NoValue`: use `f64` then. The ratio is not a count of independent trials.

**How it fits:** This function calls [grossVitellsPGlobal](#grossvitellspglobal). For independent trials, [sidakPGlobal](#sidakpglobal) is the direct choice. See the [look-elsewhere effect](https://en.wikipedia.org/wiki/Look-elsewhere_effect).

**Sources:** Gross and Vitells (2010): no locator yet; not read. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/lee.md#trials_factor) (complete).

### sidakPGlobal

```php
Stats::sidakPGlobal(float $pLocal, float $trials): float
Stats::sidakPGlobalF32(float $pLocal, float $trials): float
Stats::sidakPGlobalU(Measured $pLocal, Measured $trials): MeasuredResult
Stats::sidakPGlobalPropagate(array $value, array $stdDev, ?array $corr = null): Propagated
Stats::sidakPGlobalF32U(Measured $pLocal, Measured $trials): MeasuredResult
Stats::sidakPGlobalF32Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
```

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Uncertain form:** `sidak_p_global_u` takes one `Measured` (a value and its `std_dev`) for each real input, in the order of `sidak_p_global`. The value is the same as the plain result. **Limits that give a warning:** an input range of finite p_local in [0,1]; finite trials>=1; when an input plus or minus 2 `std_dev` leaves it, you get the result and a `near_limit` warning that names the input. A value outside the range is an error. **Corners and jumps:** where the formula changes within 2 `std_dev` and the step is small, you get the result with a `near_limit` warning and the larger `+/-`; where the step is large, that output is unavailable and the reason is given. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

**More detail:** The result is `1 - (1 - p_local)^trials`: the chance that at least one of `trials` independent tests gives a p-value as small as `p_local`. For `p_local = 1e-12` and 100 trials, the result is about `1e-10`. The code computes it as `-expm1(trials * ln(1 - p_local))`, so a small result keeps its digits. This is the [Sidak correction](https://en.wikipedia.org/wiki/%C5%A0id%C3%A1k_correction). It is right for independent trials only, not for correlated ones. The limits `p_local = 0` and `p_local = 1` are allowed, and `trials` is a number, not a count.

**How it fits:** For a search over a continuous parameter, use [grossVitellsPGlobal](#grossvitellspglobal). Take `p_local` from [poissonSf](#poissonsf) or [discoveryPValue](#discoverypvalue).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/lee.md#sidak_p_global) (complete).

### betaCdf

```php
Stats::betaCdf(float $x, float $a, float $b): float
Stats::betaCdfF32(float $x, float $a, float $b): float
```

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:**
- `x`: a number from 0 to 1.
- `a`: the first shape, finite, above 0, at most 2,000,000.
- `b`: the second shape, finite, above 0, at most 2,000,000.

**Result:** The regularized incomplete beta function, a number from 0 to 1. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the series does not converge (`Error::NoValue`).

**Method:** It sums a continued fraction and uses the mirror form `1 - I(1-x; b, a)` for large `x`.

**More detail:** `beta_cdf(0.3, 1.0, 1.0)` is 0.3, and `beta_cdf(0.5, 3.0, 1.0)` is 0.125. The prefactor uses a saddle-point form with a Stirling remainder, so large `a` and `b` keep their digits. The measured accuracy is in the expansion note.

**How it fits:** [betaQuantile](#betaquantile) is the inverse. [fractionIntervalBayes](#fractionintervalbayes) uses both.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/beta.md#beta_cdf) (complete).

### betaQuantile

```php
Stats::betaQuantile(float $p, float $a, float $b): float
Stats::betaQuantileF32(float $p, float $a, float $b): float
```

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:**
- `p`: a probability, above 0 and below 1.
- `a`: the first shape, above 0, at most 2,000,000.
- `b`: the second shape, above 0, at most 2,000,000.

**Result:** The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is below the smallest normal number (`Error::NoValue`).

**Method:** It halves the range 0 to 1 until no float lies between the ends.

**More detail:** `beta_quantile(0.25, 1.0, 1.0)` is 0.25. Feeding the result back to [betaCdf](#betacdf) returns `p` within 1e-12.

**How it fits:** This function inverts [betaCdf](#betacdf). The interval functions below call it.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/beta.md#beta_quantile) (complete).

### fractionIntervalBayes

```php
Stats::fractionIntervalBayes(int $k, int $n, float $cl, float $priorA, float $priorB): array
Stats::fractionIntervalBayesF32(int $k, int $n, float $cl, float $priorA, float $priorB): array
```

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

**How it fits:** Uses [betaQuantile](#betaquantile). [fractionMedianBayes](#fractionmedianbayes) gives the middle of the same posterior.

**Sources:** Cameron (2011): Eq. 2, 3 (uniform prior), Section 3 (Jeffreys prior); read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_interval_bayes) (complete).

### fractionMedianBayes

```php
Stats::fractionMedianBayes(int $k, int $n, float $priorA, float $priorB): float
Stats::fractionMedianBayesF32(int $k, int $n, float $priorA, float $priorB): float
```

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. There is no default.

**Result:** The median, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the quantile has no value (`Error::NoValue`).

**Method:** It is the quantile at 1/2 of the posterior of [fractionIntervalBayes](#fractionintervalbayes).

**More detail:** For `k = 0` it is above 0, and for `k = n` it is below 1, so it never claims a certain result.

**How it fits:** Uses [betaQuantile](#betaquantile).

**Sources:** Cameron (2011): Eq. 2, 3 (uniform prior), Section 3 (Jeffreys prior); read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_median_bayes) (complete).

### fractionIntervalExact

```php
Stats::fractionIntervalExact(int $k, int $n, float $cl): array
Stats::fractionIntervalExactF32(int $k, int $n, float $cl): array
```

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1. `low` is 0 for `k = 0` and `high` is 1 for `k = n`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile has no value (`Error::NoValue`).

**Method:** It uses the beta quantiles `beta_quantile(alpha/2, k, n-k+1)` and `beta_quantile(1 - alpha/2, k+1, n-k)`.

**More detail:** It contains the uniform-prior Bayesian interval, and its coverage is at least `cl`. The ends for `k = 0` and `k = n` are the closed forms `1 - (alpha/2)^(1/n)` and `(alpha/2)^(1/n)`.

**How it fits:** Uses [betaQuantile](#betaquantile). Compare [fractionIntervalWilson](#fractionintervalwilson).

**Sources:** Cameron (2011): Eq. 5 to 8 (Clopper and Pearson); read directly. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_interval_exact) (complete).

### fractionIntervalWilson

```php
Stats::fractionIntervalWilson(int $k, int $n, float $cl): array
Stats::fractionIntervalWilsonF32(int $k, int $n, float $cl): array
```

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves `(k/n - p)^2 = z^2 p (1-p) / n` for `p`, with `z = z_from_p(alpha/2)`, and finds the second root without a subtraction.

**More detail:** `low` is exactly 0 for `k = 0` and `high` is exactly 1 for `k = n`. For `k = 0`, `high = z^2 / (n + z^2)`.

**How it fits:** Uses [zFromP](#zfromp). Compare [fractionIntervalExact](#fractionintervalexact).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/fraction.md#fraction_interval_wilson) (complete).

### countRatioInterval

```php
Stats::countRatioInterval(int $a, int $b, float $exposureA, float $exposureB, float $cl, int $method, float $priorA, float $priorB): array
Stats::countRatioIntervalF32(int $a, int $b, float $exposureA, float $exposureB, float $cl, int $method, float $priorA, float $priorB): array
```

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

**How it fits:** Uses [fractionIntervalExact](#fractionintervalexact), [fractionIntervalWilson](#fractionintervalwilson) and [fractionIntervalBayes](#fractionintervalbayes).


**Languages:** Rust, Fortran (`physstats_count_ratio_interval`, `physstats_hardness_ratio_interval`), MATLAB (`ricemath.physstats.count_ratio_interval`, `ricemath.physstats.hardness_ratio_interval`), COBOL (`rm_physstats_count_ratio_interval`, `rm_physstats_hardness_ratio_interval`), Perl (`count_ratio_interval`, `hardness_ratio_interval`), Excel with the XLL (`COUNT_RATIO_INTERVAL`, `HARDNESS_RATIO_INTERVAL`), Go (`CountRatioInterval`, `HardnessRatioInterval`), Ada (`Count_Ratio.Count_Ratio_Interval`, `Count_Ratio.Hardness_Ratio_Interval`), JavaScript over WebAssembly (`countRatioInterval`, `hardnessRatioInterval`) and Excel with the Office add-in (`PHYSSTATS.COUNT_RATIO_INTERVAL`, `PHYSSTATS.HARDNESS_RATIO_INTERVAL`). In JavaScript the method is `'exact'`, `'wilson'` or `{ kind: 'bayes', priorA, priorB }`, and the absent upper limit is `high: null`, not a number. In Excel the method is the number 0 (exact), 1 (Wilson) or 2 (Bayes) with the two prior cells, and the absent upper limit is the cell error `#N/A`. In Fortran the absent upper limit is NaN and the status argument is `PHYSSTATS_ABSENT_LIMIT`. In MATLAB it is `NaN` and the kind `absent_limit`. In COBOL the status field is `RM-ABSENT-LIMIT` and the upper value is NaN, not a real-looking number. In Perl it is `undef` and the kind is `'absent_limit'`. In the XLL it is the cell error `#N/A`. In every language `hardness_ratio_interval` gives the upper limit 1. In Ada the absent upper limit is a result with `Has_High` False and no `High`; `Hardness_Ratio_Interval` gives the upper limit 1. In Go the absent upper limit is the value `hasHigh = false` (the result is `low, high, hasHigh, err`), and `high` is 0 then; `HardnessRatioInterval` gives the upper limit 1.

**Worked example:** 5 events above and 2 below, equal exposure, 90 % level, `Exact`: the ratio is from 0.518 to 17.7. With 5 above and 0 below the lower limit is 1.22 and there is no upper limit.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/expansion/count-ratio.md#count_ratio_interval) (complete).

### hardnessRatioInterval

```php
Stats::hardnessRatioInterval(int $hard, int $soft, float $exposureHard, float $exposureSoft, float $cl, int $method, float $priorA, float $priorB): array
Stats::hardnessRatioIntervalF32(int $hard, int $soft, float $exposureHard, float $exposureSoft, float $cl, int $method, float $priorA, float $priorB): array
```

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` above.
- `exposure_hard`, `exposure_soft`, `cl`, `method`: as above.

**Result:** `[low, high]`, two numbers from -1 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`. For equal exposure this is `2 p - 1` of the limits of the fraction. A missing upper limit of `r` gives the upper limit 1.

**More detail:** The background is not subtracted; for a source with background use the on/off functions.

**How it fits:** Uses [countRatioInterval](#countratiointerval).


**Worked example:** 5 hard and 2 soft counts, equal exposure, 90 % level, `Exact`: the hardness ratio is from -0.317 to 0.893.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/expansion/count-ratio.md#hardness_ratio_interval) (complete).

### cash

```php
Stats::cash(array $counts, array $model): float
Stats::cashF32(array $counts, array $model): float
```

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

```php
Stats::cstat(array $counts, array $model): float
Stats::cstatF32(array $counts, array $model): float
```

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).

**Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.

**More detail:** `cstat` minus [cash](#cash) is `2 sum (n ln n - n)`. For one bin, the value is [lrDiscoveryZ](#lrdiscoveryz) squared.

**How it fits:** [cstatExpected](#cstatexpected) gives the mean and variance of this value.

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cash.md#cstat) (complete).

### cstatExpected

```php
Stats::cstatExpected(array $model): array
Stats::cstatExpectedF32(array $model): array
```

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

```php
Stats::wstat(array $onCounts, array $offCounts, array $modelSignal, float $tau): float
Stats::wstatF32(array $onCounts, array $offCounts, array $modelSignal, float $tau): float
```

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:**
- `on_counts`: the counts in the signal region. A slice, each 0 to 1,000,000, at least 1.
- `off_counts`: the counts in the control region. Same length.
- `tau`: the control exposure divided by the signal exposure. Finite, above 0.
- `model_signal`: the expected signal per bin. Same length, each 0 or more.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin gives no value (`Error::NoValue`).

**Method:** It sums [onoffQ](#onoffq) over the bins; each background is at its best value.

**More detail:** The best background can be 0 when the off count is 0. W then does not follow the chi-square law closely. For one bin with `s = 0` the value is [liMaZ](#limaz) squared.

**How it fits:** Calls [onoffProfileB](#onoffprofileb) through [onoffQ](#onoffq).

**Sources:** no outside source. [How it works](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/methods/cash.md#wstat) (complete).

<!-- END GENERATED: tools/gen_php.py sections -->

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

### 0.1.2

The PHP package over the C library with FFI: a static method for each C function, in double and in single precision, the measured and propagate forms with standard deviations and notes, and one exception class.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

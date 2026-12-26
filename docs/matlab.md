# ricemath.physstats, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#vb)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

The MATLAB and Octave package is `ricemath.physstats`. It calls the same Rust code as the other languages, through one MEX file (a compiled file that MATLAB and Octave load) linked to the C library.

## Install

The package is in this repository only. It is in no package registry. You build it from a checkout.

- **Octave:** version 8 or later. You need `mkoctfile`, a C compiler, Python 3, `tar` and Rust.
- **MATLAB:** you need a configured C compiler. The commands below are for Linux. Other platforms need their own library file names and linker options. The project has no MATLAB licence, so the MATLAB build is a step for the owner of a licence.
- **Import line:** MATLAB and Octave have no import line. Write the full name, `ricemath.physstats.<function>(...)`, in each call. In Octave, run `pkg('load', 'ricemath-physstats')` once in each session.

### Build and install with Octave

Use Octave 8+, `mkoctfile`, a C compiler, Python 3, `tar`, and Rust with locked dependencies available offline. From the checkout root, the gate builds with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-phys-stats-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_physstats_mex.mex
```

In Octave from the checkout root, add the bindings, build outside the checkout, then install:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target', 'matlab', ...
                                      'ricemath_physstats_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
       fullfile(root, 'target', 'matlab'));
clear ricemath_physstats_mex ricemath_physstats_call;
pkg('load', 'ricemath-physstats');
ricemath.physstats.normal_sf(3)
```

`build_pkg(out_dir, mex_file)` returns `ricemath-physstats-0.1.2.tar.gz` as an absolute path. It rejects checkout destinations and removes its temporary staging folder.
The archive contains `matlab/src`, generated `+ricemath`, the prebuilt MEX, `DESCRIPTION`, both licences, `COPYING`, and `INDEX` from `gen_mex.py --list` plus `version`.
Installation uses the prebuilt MEX with its statically linked library. Run `pkg load` each session; remove with `pkg('unload', 'ricemath-physstats')`, then `pkg('uninstall', '-local', 'ricemath-physstats')`.

### Build with MATLAB

Build the Rust static library above. With a configured C compiler, use this Linux command; other platforms need native library filenames and linker options:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_phys_stats_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_physstats_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

`-R2017b` selects the gateway's separate-complex API. Compile a fresh MATLAB MEX; MATLAB does not use Octave's binary or `pkg` installer.
The gate has no MATLAB licence. MATLAB compilation, execution and `checkcode` on wrappers, the shared helper and example are owner steps (D54).

## Quick start

This program gets four results and one error. The second block shows what it prints.

```matlab
% Typical counting-experiment calls and a returned error.
% Copyright (c) 2026 Kevin J. Rice
fprintf('normal_sf(3) = %.12g\n', ricemath.physstats.normal_sf(3));
fprintf('asimov_discovery_z(10, 100) = %.12g\n', ...
        ricemath.physstats.asimov_discovery_z(10, 100));
fprintf('poisson_pmf(10, 3.2) = %.12g\n', ricemath.physstats.poisson_pmf(10, 3.2));
observed = ricemath.physstats.discovery_p_value(10, 3.2);
fprintf('discovery_p_value(10, 3.2) = [%.12g, %.12g]\n', observed.p, observed.z);
fprintf('sidak_p_global(single(0.01), 5) = %.12g\n', ...
        ricemath.physstats.sidak_p_global(single(0.01), 5));
[value, fault] = ricemath.physstats.asimov_discovery_z(10, 0);
fprintf('error: status=%.12g kind=%s field=%s reason=%s\n', ...
        fault.status, fault.kind_name, fault.field, fault.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
normal_sf(3) = 0.00134989803163
asimov_discovery_z(10, 100) = 0.983991644757
poisson_pmf(10, 3.2) = 0.00126472006344
discovery_p_value(10, 3.2) = [0.00176188786818, 2.91791749451]
sidak_p_global(single(0.01), 5) = 0.0490099489689
error: status=513 kind=invalid_input field=b reason=must be above 0
```

The last call has `b` equal to 0, which is not allowed. The second output, `fault`, holds the error as a struct.

## Words to know

- **Event:** one thing that you count, such as a flash in a detector.
- **Count:** how many events you saw. It is a whole number.
- **Background:** events that happen without the effect you look for.
- **Signal:** the events of the effect you look for.
- **Mean:** the average number of events that you expect.
- **Poisson distribution:** the rule for how a count of rare events varies around its mean.
- **Probability:** a number from 0 (never) to 1 (always).
- **p-value:** the probability that chance alone gives a result as extreme as yours. A small p-value means a surprising result.
- **Significance:** a p-value written as a number of standard deviations. A larger number is stronger evidence.
- **Standard deviation:** a measure of how far values spread around the average.
- **Gaussian:** the bell-curve shape.
- **Tail:** the part of a distribution far from the middle.
- **Confidence level:** how sure the method is to contain the true value, such as 0.9 for 90 percent.
- **Upper limit:** a value that the true signal is below, at a given confidence level.
- **Test statistic:** one number, such as `q`, that measures how far the data is from a hypothesis.
- **Likelihood ratio:** a comparison of how well two models fit the data.
- **Profile likelihood:** a likelihood where the other unknown values are set to their best fit.
- **Asimov data:** a made-up data set that equals the expected values. It replaces many trial experiments.
- **CLs:** a limit method that does not claim too much when the data is low.
- **Look-elsewhere effect:** a chance peak is more likely when you search in many places.
- **NaN:** "not a number", a special value for a failed calculation.

## Functions

Use full namespace calls. Inputs are full, real numeric arrays with singleton broadcasting. Any `single` input (including counts) selects C `_f32` and single floating results; otherwise floating inputs/results are double.
Counts must fit `uint32`; the core maximum is 1,000,000. Count results remain `uint32`. One-value results are arrays; multiple values form scalar structs with broadcast-shaped fields.
Counts and means are event numbers; probabilities, confidence levels, likelihood ratios and exposure/trial factors are dimensionless. Significances are Gaussian standard deviations; `sigma` sets expected-limit units.

Octave and MATLAB differ in the install only: Octave installs the package with `pkg` and loads it with `pkg load`. MATLAB uses `addpath` and a MEX file that you compile with `mex`. The calls, the results and the errors are the same.

These are the 30 functions. Select a name to read its section.

| Function | What it does |
|---|---|
| [`normal_sf`](#normal_sf) | Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. |
| [`normal_cdf`](#normal_cdf) | Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. |
| [`z_from_p`](#z_from_p) | Tells you how many standard deviations a p-value is worth. |
| [`poisson_pmf`](#poisson_pmf) | Tells you how likely it is to count exactly `n` events when you expect `mu`. |
| [`poisson_cdf`](#poisson_cdf) | Tells you how likely it is to count `n` events or fewer when you expect `mu`. |
| [`poisson_sf`](#poisson_sf) | Tells you how likely it is to count `n` events or more when you expect `mu`. |
| [`upper_limit`](#upper_limit) | Tells you the largest average that still fits a count of `n` events at your confidence level. |
| [`lower_limit`](#lower_limit) | Tells you the smallest average that still fits a count of `n` events at your confidence level. |
| [`central_interval`](#central_interval) | Gives you a low and a high value for the average that fit a count of `n` events. |
| [`asimov_discovery_z`](#asimov_discovery_z) | Tells you how strong a signal of size `s` over a background `b` will look on average. |
| [`asimov_discovery_z_unc`](#asimov_discovery_z_unc) | Does the same as `asimov_discovery_z`, and also counts the doubt about the background. |
| [`asimov_exclusion_z`](#asimov_exclusion_z) | Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. |
| [`discovery_p_value`](#discovery_p_value) | Tells you how likely it is that the background alone gives `n` events or more. |
| [`lr_discovery_z`](#lr_discovery_z) | Tells you the significance of `n` events over a background `b` by the likelihood ratio. |
| [`discovery_count`](#discovery_count) | Tells you the smallest count that would be a discovery at significance `z` over a background `b`. |
| [`cls_values`](#cls_values) | Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. |
| [`cls_upper_limit`](#cls_upper_limit) | Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. |
| [`cls_expected_limits`](#cls_expected_limits) | Tells you the limits that you expect to get when only the background is present. |
| [`fc_acceptance`](#fc_acceptance) | Tells you which counts the method accepts when the true signal is `mu`. |
| [`fc_interval`](#fc_interval) | Gives you the range of signal values that fit your count `n` over a background `b`. |
| [`p_value_from_q`](#p_value_from_q) | Turns a test statistic `q` into a p-value and a significance. |
| [`p_value_q_tilde`](#p_value_q_tilde) | Does the same for the one-sided limit statistic, which cannot go below zero signal. |
| [`cls_from_q`](#cls_from_q) | Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. |
| [`expected_cls_limit`](#expected_cls_limit) | Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. |
| [`li_ma_z`](#li_ma_z) | Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. |
| [`onoff_profile_b`](#onoff_profile_b) | Tells you the best fit for the background when the signal is fixed to `s`. |
| [`onoff_q`](#onoff_q) | Gives you the test statistic for a signal `s` in an on/off search. |
| [`gross_vitells_p_global`](#gross_vitells_p_global) | Tells you the chance that a peak this high shows up anywhere in your search range. |
| [`trials_factor`](#trials_factor) | Tells you how many times larger the global p-value is than the local one. |
| [`sidak_p_global`](#sidak_p_global) | Tells you the chance that at least one of several independent trials gives a p-value this small. |

**Gaussian tails and significance**

### `normal_sf`

- **In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- **Call:** `ricemath.physstats.normal_sf(z)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | double or single, real, full array; scalar or array | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN (not a number) |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The upper-tail probability, from 0 to 1.
- **Errors:** it fails when `z` is NaN (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.normal_sf(3));
```

Printed result:

```text
0.00134989803163
```

- **Method:** It uses the complementary error function, so small tails stay exact.

### `normal_cdf`

- **In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:** `ricemath.physstats.normal_cdf(z)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | double or single, real, full array; scalar or array | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The lower-tail probability, from 0 to 1.
- **Errors:** it fails when `z` is NaN (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.normal_cdf(3));
```

Printed result:

```text
0.998650101968
```

- **Method:** It uses the error function.

### `z_from_p`

- **In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:** `ricemath.physstats.z_from_p(p)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | double or single, real, full array; scalar or array | none | the p-value (a probability) | At least the smallest normal number of the type, and below 1 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The significance `z`, in standard deviations.
- **Errors:** it fails when `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.z_from_p(0.05));
```

Printed result:

```text
1.64485362695
```

- **Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

**Poisson probabilities**

### `poisson_pmf`

- **In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `ricemath.physstats.poisson_pmf(n, mu)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `mu` | double or single, real, full array; scalar or array | none (expected count) | the expected number of events | A finite number from 0 to 10,000,000 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The probability of exactly `n` events, from 0 to 1.
- **Errors:** it fails when `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.poisson_pmf(10, 3.2));
```

Printed result:

```text
0.00126472006344
```

- **Method:** It works in logarithms, so large counts do not overflow.

### `poisson_cdf`

- **In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `ricemath.physstats.poisson_cdf(n, mu)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `mu` | double or single, real, full array; scalar or array | none (expected count) | the expected number of events | A finite number from 0 to 10,000,000 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The probability of `n` events or fewer, from 0 to 1.
- **Errors:** it fails when `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.poisson_cdf(10, 3.2));
```

Printed result:

```text
0.999502832195
```

- **Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `poisson_sf`

- **In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `ricemath.physstats.poisson_sf(n, mu)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `mu` | double or single, real, full array; scalar or array | none (expected count) | the expected number of events | A finite number from 0 to 10,000,000 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The probability of `n` events or more, from 0 to 1.
- **Errors:** it fails when `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.poisson_sf(10, 3.2));
```

Printed result:

```text
0.00176188786818
```

- **Method:** It uses the upper tail directly, so a small tail keeps its digits.

**Classical Poisson limits**

### `upper_limit`

- **In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:** `ricemath.physstats.upper_limit(n, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The upper limit of the mean, as an expected count.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.upper_limit(5, 0.9));
```

Printed result:

```text
9.27467389335
```

- **Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `lower_limit`

- **In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:** `ricemath.physstats.lower_limit(n, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The lower limit of the mean, as an expected count. It is 0 when `n` is 0.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.lower_limit(5, 0.9));
```

Printed result:

```text
2.43259102596
```

- **Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `central_interval`

- **In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:** `ricemath.physstats.central_interval(n, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). A pair `[low, high]` of expected counts. Fields: `lower`, `upper`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.central_interval(5, 0.9);
fprintf('lower=%.12g upper=%.12g\n', ...
        r.lower, r.upper);
```

Printed result:

```text
lower=1.97014956806 upper=10.5130349087
```

- **Method:** It puts half of the missing probability in each tail.

**Asimov significance**

### `asimov_discovery_z`

- **In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:** `ricemath.physstats.asimov_discovery_z(s, b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | double or single, real, full array; scalar or array | none | the expected signal count | A finite number, 0 or more |
| `b` | double or single, real, full array; scalar or array | none | the expected background count | A finite number above 0 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The expected discovery significance, in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or `s / b` is not finite. Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.asimov_discovery_z(10, 100));
```

Printed result:

```text
0.983991644757
```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `asimov_discovery_z_unc`

- **In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:** `ricemath.physstats.asimov_discovery_z_unc(s, b, sigma_b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | double or single, real, full array; scalar or array | none | the expected signal count | A finite number, 0 or more |
| `b` | double or single, real, full array; scalar or array | none | the expected background count | A finite number above 0 |
| `sigma_b` | double or single, real, full array; scalar or array | none | the spread of the background count | A finite number, 0 or more |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The expected discovery significance, in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.asimov_discovery_z_unc(10, 100, 10));
```

Printed result:

```text
0.690196063297
```

- **Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `asimov_exclusion_z`

- **In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:** `ricemath.physstats.asimov_exclusion_z(s, b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | double or single, real, full array; scalar or array | none | the expected signal count | A finite number, 0 or more |
| `b` | double or single, real, full array; scalar or array | none | the expected background count | A finite number above 0 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The expected exclusion significance, in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or `s / b` is not finite. Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.asimov_exclusion_z(10, 100));
```

Printed result:

```text
0.968485435686
```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

**Observed count significance**

### `discovery_p_value`

- **In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:** `ricemath.physstats.discovery_p_value(n, b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 1 to 1,000,000 |
| `b` | double or single, real, full array; scalar or array | none | the expected background count | A finite number above 0, up to 10,000,000 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations. Fields: `p`, `z`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the p-value is too small for the type or is not below 1 (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.discovery_p_value(10, 3.2);
fprintf('p=%.12g z=%.12g\n', ...
        r.p, r.z);
```

Printed result:

```text
p=0.00176188786818 z=2.91791749451
```

- **Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `lr_discovery_z`

- **In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:** `ricemath.physstats.lr_discovery_z(n, b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `b` | double or single, real, full array; scalar or array | none | the expected background count | A finite number above 0, up to 10,000,000 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The significance in standard deviations. It is negative when `n` is below `b`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.lr_discovery_z(10, 3.2));
```

Printed result:

```text
3.03128449073
```

- **Method:** It uses the signed square root of the likelihood ratio test statistic.

### `discovery_count`

- **In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:** `ricemath.physstats.discovery_count(b, z)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | double or single, real, full array; scalar or array | none | the expected background count | A finite number above 0, up to 10,000,000 |
| `z` | double or single, real, full array; scalar or array | standard deviations | the significance you want, in standard deviations | A finite number above 0 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). The smallest whole count that reaches the significance. Fields: `uint32`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the count would pass 1,000,000 (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.discovery_count(3.2, 5);
fprintf('uint32=%.12g\n', ...
        r.uint32);
```

Printed result:

```text
uint32=17
```

- **Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

**CLs method and expected bands**

### `cls_values`

- **In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:** `ricemath.physstats.cls_values(n, s, b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `s` | double or single, real, full array; scalar or array | none | the expected signal count | A finite number, 0 or more |
| `b` | double or single, real, full array; scalar or array | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second. Fields: `cl_sb`, `cl_b`, `cls`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or `CLb` is too small for the type (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.cls_values(5, 3, 2);
fprintf('cl_sb=%.12g cl_b=%.12g cls=%.12g\n', ...
        r.cl_sb, r.cl_b, r.cls);
```

Printed result:

```text
cl_sb=0.615960654833 cl_b=0.983436391519 cls=0.626335022931
```

- **Method:** It takes Poisson lower-tail sums and divides them.

### `cls_upper_limit`

- **In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:** `ricemath.physstats.cls_upper_limit(n, b, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `b` | double or single, real, full array; scalar or array | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The upper limit of the signal, as an expected count.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the search for the root fails (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.cls_upper_limit(5, 2, 0.95));
```

Printed result:

```text
8.54172183032
```

- **Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `cls_expected_limits`

- **In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:** `ricemath.physstats.cls_expected_limits(b, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | double or single, real, full array; scalar or array | none | the expected background count | A finite number above 0, up to 10,000,000 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). Five limits as expected counts, from the lowest band to the highest band, with the median in the middle. Fields: `minus_2`, `minus_1`, `median`, `plus_1`, `plus_2`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or a quantile count passes 1,000,000 or the root search fails (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.cls_expected_limits(3, 0.95);
fprintf('minus_2=%.12g minus_1=%.12g median=%.12g plus_1=%.12g plus_2=%.12g\n', ...
        r.minus_2, r.minus_1, r.median, r.plus_1, r.plus_2);
```

Printed result:

```text
minus_2=2.99573227355 minus_1=3.64326244622 median=5.39544954164 plus_1=7.66305931497 plus_2=10.1708927337
```

- **Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

**Feldman-Cousins Poisson intervals**

### `fc_acceptance`

- **In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:** `ricemath.physstats.fc_acceptance(mu, b, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | double or single, real, full array; scalar or array | none (expected count) | the signal mean you test | A finite number from 0 to 10,000,000 |
| `b` | double or single, real, full array; scalar or array | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `uint32`. A pair `[low, high]` of whole counts. Counts between them are accepted. Fields: `n_low`, `n_high`, `uint32`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). The sum `mu + b` must also be at most 10,000,000. Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.fc_acceptance(2, 3, 0.9);
fprintf('n_low=%u n_high=%u uint32=%u\n', ...
        r.n_low, r.n_high, r.uint32);
```

Printed result:

```text
n_low=2 n_high=9
```

- **Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `fc_interval`

- **In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:** `ricemath.physstats.fc_interval(n, b, cl, step, mu_max)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `b` | double or single, real, full array; scalar or array | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |
| `step` | double or single, real, full array; scalar or array | none | the spacing of the signal values to try | A finite number above 0 |
| `mu_max` | double or single, real, full array; scalar or array | none | the largest signal value to try | A finite number, 0 or more. `mu_max / step` must be at most 1,000,000 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). A pair `[low, high]` of signal values on the grid. Fields: `lower`, `upper`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.fc_interval(5, 3, 0.9, 0.05, 15);
fprintf('lower=%.12g upper=%.12g\n', ...
        r.lower, r.upper);
```

Printed result:

```text
lower=0 upper=6.95
```

- **Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

**Asymptotic profile likelihood**

### `p_value_from_q`

- **In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:** `ricemath.physstats.p_value_from_q(q)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | double or single, real, full array; scalar or array | none | the test statistic | A finite number, 0 or more |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). A pair `[p, z]`: the p-value and the significance in standard deviations. Fields: `p`, `z`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.p_value_from_q(9);
fprintf('p=%.12g z=%.12g\n', ...
        r.p, r.z);
```

Printed result:

```text
p=0.00134989803163 z=3
```

- **Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `p_value_q_tilde`

- **In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:** `ricemath.physstats.p_value_q_tilde(q, mu_over_sigma)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | double or single, real, full array; scalar or array | none | the test statistic | A finite number, 0 or more |
| `mu_over_sigma` | double or single, real, full array; scalar or array | none | the tested signal divided by its spread | A finite number above 0 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). A pair `[p, z]`: the p-value and the significance in standard deviations. Fields: `p`, `z`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.p_value_q_tilde(9, 1.5);
fprintf('p=%.12g z=%.12g\n', ...
        r.p, r.z);
```

Printed result:

```text
p=8.84172852008e-05 z=3.75
```

- **Method:** It uses the asymptotic formula with a boundary at zero signal.

### `cls_from_q`

- **In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:** `ricemath.physstats.cls_from_q(q, q_asimov)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | double or single, real, full array; scalar or array | none | the test statistic of the data | A finite number, 0 or more |
| `q_asimov` | double or single, real, full array; scalar or array | none | the test statistic of the Asimov data | A finite number, 0 or more |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. CLs, a number from 0 to 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.cls_from_q(4, 9));
```

Printed result:

```text
0.0270402020747
```

- **Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `expected_cls_limit`

- **In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:** `ricemath.physstats.expected_cls_limit(sigma, cl, n_sigma)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | double or single, real, full array; scalar or array | none | the spread of the signal estimate | A finite number above 0 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |
| `n_sigma` | double or single, real, full array; scalar or array | standard deviations | the band, in standard deviations from the median (0 is the median) | A finite number |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The expected limit, in the unit of `sigma`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the p-value is outside the normal range (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.expected_cls_limit(1, 0.95, 0));
```

Printed result:

```text
1.95996398454
```

- **Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

**On/off profile likelihood**

### `li_ma_z`

- **In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:** `ricemath.physstats.li_ma_z(n_on, n_off, alpha)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the count in the signal region | A whole number, 0 to 1,000,000 |
| `n_off` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the count in the control region | A whole number, 0 to 1,000,000 |
| `alpha` | double or single, real, full array; scalar or array | none | the ratio of the exposure of the signal region to that of the control region | A finite number above 0 |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The significance in standard deviations. It is 0 when both counts are 0.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.li_ma_z(60, 100, 0.5));
```

Printed result:

```text
1.10736626789
```

- **Method:** It uses the signed square root of the likelihood ratio (the method of Li and Ma).

### `onoff_profile_b`

- **In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:** `ricemath.physstats.onoff_profile_b(n_on, n_off, tau, s)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the count in the signal region | A whole number, 0 to 1,000,000 |
| `n_off` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the count in the control region | A whole number, 0 to 1,000,000 |
| `tau` | double or single, real, full array; scalar or array | none | the ratio of the control exposure to the signal exposure | A finite number above 0 |
| `s` | double or single, real, full array; scalar or array | none | the fixed signal count | A finite number, 0 or more |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The fitted background in the signal region, as an expected count.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the result is not finite (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.onoff_profile_b(60, 100, 2, 10));
```

Printed result:

```text
50
```

- **Method:** It solves a quadratic equation in closed form.

### `onoff_q`

- **In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:** `ricemath.physstats.onoff_q(n_on, n_off, tau, s)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the count in the signal region | A whole number, 0 to 1,000,000 |
| `n_off` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the count in the control region | A whole number, 0 to 1,000,000 |
| `tau` | double or single, real, full array; scalar or array | none | the ratio of the control exposure to the signal exposure | A finite number above 0 |
| `s` | double or single, real, full array; scalar or array | none | the signal count to test | A finite number, 0 or more |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The test statistic `q`, 0 or more.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the result is not finite (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.onoff_q(60, 100, 2, 10));
```

Printed result:

```text
0
```

- **Method:** It compares the likelihood at the fitted background with the best fit.

**Look-elsewhere corrections**

### `gross_vitells_p_global`

- **In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:** `ricemath.physstats.gross_vitells_p_global(q, n_ref, q_ref)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | double or single, real, full array; scalar or array | none | the test statistic of the peak | A finite number, 0 or more |
| `n_ref` | double or single, real, full array; scalar or array | none | the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more | any value, as the meaning says |
| `q_ref` | double or single, real, full array; scalar or array | none | the reference level | A finite number, 0 or more |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The global p-value bound. It is not cut at 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the result is not finite (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.gross_vitells_p_global(9, 2, 1));
```

Printed result:

```text
0.0379811758091
```

- **Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `trials_factor`

- **In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:** `ricemath.physstats.trials_factor(q, n_ref, q_ref)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | double or single, real, full array; scalar or array | none | the test statistic of the peak | A finite number, 0 or more |
| `n_ref` | double or single, real, full array; scalar or array | none | the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more | any value, as the meaning says |
| `q_ref` | double or single, real, full array; scalar or array | none | the reference level | A finite number, 0 or more |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The ratio of the global p-value to the local p-value.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the local p-value is too small for the type (identifier `ricemath:physstats:no_value`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.trials_factor(9, 2, 1));
```

Printed result:

```text
28.1363294998
```

- **Method:** It divides `gross_vitells_p_global` by the local p-value.

### `sidak_p_global`

- **In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:** `ricemath.physstats.sidak_p_global(p_local, trials)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p_local` | double or single, real, full array; scalar or array | none | the local p-value | A finite number from 0 to 1 |
| `trials` | double or single, real, full array; scalar or array | none | the number of independent trials | A finite number, 1 or more |

- **Result:** a `double` array (`single` when an input is `single`) with the size of the broadcast inputs. The global p-value, from 0 to 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.sidak_p_global(0.01, 5));
```

Printed result:

```text
0.0490099501
```

- **Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### `onoff_p_bi`

- **In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:** `ricemath.physstats.onoff_p_bi(n_on, n_off, tau)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | numeric (double, single or an integer class), real, full array; scalar or array | none | the count in the signal region | A whole number, 0 to 1,000,000 |
| `n_off` | numeric (double, single or an integer class), real, full array; scalar or array | none | the count in the control region | A whole number, 0 to 1,000,000 |
| `tau` | double or single, real, full array; scalar or array | none | the ratio of the control exposure to the signal exposure | A finite number above 0 |

- **Result:** an array with the size of the broadcast inputs, class `double` (`single` when an input is `single`). The p-value in 0 to 1. For `n_on = 0` it is 1.
- **Errors:** it fails when `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (identifier `ricemath:physstats:invalid_input`), or the incomplete beta function has no value (identifier `ricemath:physstats:no_value`). Catch it with `try ... catch err`.
- **Example:**

```matlab
p = ricemath.physstats.onoff_p_bi(10, 5, 2);
fprintf('%.12g\n', p);
```

Printed result:

```text
0.00850427144033
```

- **Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

### `onoff_z_bi`

- **In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:** `ricemath.physstats.onoff_z_bi(n_on, n_off, tau)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | numeric (double, single or an integer class), real, full array; scalar or array | none | the count in the signal region | A whole number, 1 to 1,000,000 |
| `n_off` | numeric (double, single or an integer class), real, full array; scalar or array | none | the count in the control region | A whole number, 0 to 1,000,000 |
| `tau` | double or single, real, full array; scalar or array | none | the ratio of the control exposure to the signal exposure | A finite number above 0 |

- **Result:** an array with the size of the broadcast inputs, class `double` (`single` when an input is `single`). The significance in standard deviations. It is negative when the p-value is above 1/2.
- **Errors:** it fails when `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (identifier `ricemath:physstats:invalid_input`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (identifier `ricemath:physstats:no_value`). Catch it with `try ... catch err`.
- **Example:**

```matlab
z = ricemath.physstats.onoff_z_bi(10, 5, 2);
fprintf('%.12g\n', z);
```

Printed result:

```text
2.38652301174
```

- **Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

### `fc_gauss_acceptance`

- **In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:** `ricemath.physstats.fc_gauss_acceptance(m, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | double or single, real, full array; scalar or array | none | the true mean | A finite number, 0 or more |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level | A finite number above 0 and below 1 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity. Fields: `lower`, `upper`.
- **Errors:** it fails when `m` or `cl` is outside its limits or is not a finite number (identifier `ricemath:physstats:invalid_input`), or `cl` is too near 1 for the type (identifier `ricemath:physstats:no_value`). Catch it with `try ... catch err`.
- **Example:**

```matlab
r = ricemath.physstats.fc_gauss_acceptance(1, 0.9);
fprintf('lower=%.12g upper=%.12g\n', ...
        r.lower, r.upper);
```

Printed result:

```text
lower=-0.731250808841 upper=2.56923599808
```

- **Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### `fc_gauss_interval`

- **In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:** `ricemath.physstats.fc_gauss_interval(x, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | double or single, real, full array; scalar or array | none | the measured value | A finite number of any sign |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level | A finite number above 0 and below 1 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded. Fields: `lower`, `upper`.
- **Errors:** it fails when `x` or `cl` is outside its limits or is not a finite number (identifier `ricemath:physstats:invalid_input`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (identifier `ricemath:physstats:no_value`). Catch it with `try ... catch err`.
- **Example:**

```matlab
r = ricemath.physstats.fc_gauss_interval(1, 0.9);
fprintf('lower=%.12g upper=%.12g\n', ...
        r.lower, r.upper);
```

Printed result:

```text
lower=0 upper=2.64485362695
```

- **Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### `fc_gauss_interval_sigma`

- **In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:** `ricemath.physstats.fc_gauss_interval_sigma(x, sigma, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | double or single, real, full array; scalar or array | none | the measured value | A finite number of any sign |
| `sigma` | double or single, real, full array; scalar or array | none | the standard deviation of the measurement | A finite number above 0 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level | A finite number above 0 and below 1 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). a pair `[lo, hi]` of the same type, in the unit of `x`. Fields: `lower`, `upper`.
- **Errors:** it fails when an input is outside its limits or is not a finite number (identifier `ricemath:physstats:invalid_input`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (identifier `ricemath:physstats:no_value`). Catch it with `try ... catch err`.
- **Example:**

```matlab
r = ricemath.physstats.fc_gauss_interval_sigma(2, 2, 0.9);
fprintf('lower=%.12g upper=%.12g\n', ...
        r.lower, r.upper);
```

Printed result:

```text
lower=0 upper=5.2897072539
```

- **Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

### `version`

- **In plain words:** Tells you which version of the library the MEX file holds.

- **Call:** `ricemath.physstats.version()`. It has one output and no error output.
- **Inputs:** none.
- **Result:** a char row vector, for example `0.1.2`.
- **Errors:** none.
- **Example:** `ricemath.physstats.version()` prints the version string of your build.
- **Method:** It returns the version string of the C library.

## Errors

For numerical functions, `result = ricemath.physstats.normal_sf(3)` throws on native errors. `[result, err] = ricemath.physstats.normal_sf(3)` returns `err = []` on success, or `result = []` and an error struct on failure.
An element failure rejects the whole array. Wrapper shape/type errors still throw with two outputs. `version()` has one output; C error-kind utilities have no separate public MATLAB functions.

Identifiers use prefix `ricemath:physstats:` with `invalid_input`, `no_value`, `null_pointer`, `panic`, or `unknown`. Wrong names/shapes/types are `invalid_input`; builder path faults use `package`.
Error fields: `status` (kind plus 256 times argument position), `kind_name`, `message`, `code`, `set` (`uint32` mask), `field` and `reason`.
Optional `expected`, `found`, `index` are `uint64`; `expected_value`, `found_value` are double, present only when selected by `set`. Current core errors carry text only; details belong to the call. See [C status conventions](c-api.md).

To catch an error, use `try`:

```matlab
try
    ricemath.physstats.asimov_discovery_z(10, 0);
catch err
    disp(err.identifier);
end
```

Printed result:

```text
ricemath:physstats:invalid_input
```

## Number types

- A `single` input (counts too) makes the call use single precision. The result is `single`. Any other floating input gives `double`.
- Counts must fit `uint32`. The largest count is 1,000,000. A count result is `uint32`.
- Inputs are full, real, numeric arrays. A single value expands to fit the other inputs (broadcast).
- The gateway keeps the exact bits of the core result, including a negative zero. Decimal output rounds, so compare with `num2hex` or `typecast`.

## Measured inputs

Plain calls do not change. A call with plain numbers has the same signature, errors, result type and result bits as before, and it is not slower. This section is for a measured input: a number with a standard deviation, written `std_dev`.

A measured input is a scalar struct with the two fields `value` and `std_dev`. You can mix plain numbers and structs in one call. The arguments stay in the order of the plain call. A count (such as `n`) stays a plain number. A struct array is an error.

Plain call and measured call side by side:

```matlab
plain = ricemath.physstats.asimov_discovery_z(10, 100)
s = struct('value', 10, 'std_dev', 1);
b = struct('value', 100, 'std_dev', 5);
measured = ricemath.physstats.asimov_discovery_z(s, b)
```

The plain call returns `0.9840`. The measured call returns a struct with the fields `value` (`0.9840`), `std_dev` (`0.0997`), `gradient` (`[0.09686 -0.00477]`) and `unavailable`. A function with several outputs gives row vectors in output order, and `gradient` has one row for each output.

The calculation treats the inputs as independent. Here, `std_dev` of the result is the square root of the sum of the squares of each slope times its `std_dev`. A plain number counts as a struct with `std_dev` 0. If every input is plain or has `std_dev` 0, the result `std_dev` is 0.

For inputs that are linked (correlated), use `gradient` to get the full variance. With the slopes `g` and the standard deviations `s`, the variance is `(g .* s) * C * (g .* s)'`, where `C` is the correlation matrix:

```matlab
g = measured.gradient;
sigma = [1 5];
C = [1 0.5; 0.5 1];
correlated = sqrt((g .* sigma) * C * (g .* sigma)')
```

This prints `0.0874`, against `0.0997` for independent inputs.

If an output cannot be found, its `value`, `std_dev` and `gradient` are `NaN`, and the matching cell of `unavailable` holds the reason. The other outputs stay valid. If every output is lost, the call throws an error.

If the two-standard-deviation interval of an input leaves the range of the function, or is near a corner, the call returns the full result and also sends a warning. The warning identifier is `ricemath:physstats:near_limit` and the text names the input.

A bad `std_dev` (negative, infinite or `NaN`), a struct array or a bad `value` throws `ricemath:physstats:invalid_input`. The message names `std_dev` for a bad deviation. Core errors keep their usual identifiers.

An object from RiceMath Uncertain that is stored as a plain double (a handle that was changed to a number) cannot be recognized. The call sees only a number with `std_dev` 0 and the link between inputs is lost. Pass a struct with `value` and `std_dev` and use `gradient` for linked inputs.

## Accuracy

A validation report covers all 30 functions in double and single precision. It holds 532 test rows for double precision.
Each test row compares the result with a slow, exact calculation (mpmath, at 60 digits). Where scipy and numpy have the same function, it also compares with them in double precision.
Each row has a bound: `|result - reference| <= k * eps * scale`. Here `eps` is the size of one rounding step of the number type, and `scale` and `k` are set for each row.
The report lists the largest error of each function. For double precision, the largest value in the report is 3,095,000,000, for `onoff_q`, in the units of the report.
These values are measured errors. They are not a promise for all inputs. See the [validation report](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/validation-report.json).

**Fractions and beta functions**

### `beta_cdf`

- **In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

- **Call:** `ricemath.physstats.beta_cdf(x, a, b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | double or single, real, full array; scalar or array | none | the point | A number from 0 to 1 |
| `a` | double or single, real, full array; scalar or array | none | the first shape | A finite number above 0 |
| `b` | double or single, real, full array; scalar or array | none | the second shape | A finite number above 0 |

- **Result:** a `double` (`single` when an input is `single`): the probability below `x`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.beta_cdf(0.5, 2, 3));
```

Printed result:

```text
0.6875
```

- **Method:** It uses a continued fraction for the incomplete beta function.

### `beta_quantile`

- **In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

- **Call:** `ricemath.physstats.beta_quantile(p, a, b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | double or single, real, full array; scalar or array | none | the probability | A number from 0 to 1 |
| `a` | double or single, real, full array; scalar or array | none | the first shape | A finite number above 0 |
| `b` | double or single, real, full array; scalar or array | none | the second shape | A finite number above 0 |

- **Result:** a `double` (`single` when an input is `single`): the point `x` with `beta_cdf(x, a, b) = p`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.beta_quantile(0.5, 2, 3));
```

Printed result:

```text
0.385727568132
```

- **Method:** It inverts `beta_cdf` with a root search.

### `fraction_interval_bayes`

- **In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

- **Call:** `ricemath.physstats.fraction_interval_bayes(k, n, cl, prior_a, prior_b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of successes | A whole number, 0 to n |
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of trials | A whole number, 1 to 4,294,967,295 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level | A number above 0 and below 1 |
| `prior_a` | double or single, real, full array; scalar or array | none | the first shape of the prior | A finite number above 0 |
| `prior_b` | double or single, real, full array; scalar or array | none | the second shape of the prior | A finite number above 0 |

- **Result:** a struct with the fields `lower` and `upper` (`single` when an input is `single`): the ends of the interval for the fraction, between 0 and 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.fraction_interval_bayes(3, 10, 0.68, 1, 1);
fprintf('%.12g %.12g\n', r.lower, r.upper);
```

Printed result:

```text
0.199484763196 0.467973438948
```

- **Method:** It takes the central interval of the beta posterior.

### `fraction_median_bayes`

- **In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

- **Call:** `ricemath.physstats.fraction_median_bayes(k, n, prior_a, prior_b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of successes | A whole number, 0 to n |
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of trials | A whole number, 1 to 4,294,967,295 |
| `prior_a` | double or single, real, full array; scalar or array | none | the first shape of the prior | A finite number above 0 |
| `prior_b` | double or single, real, full array; scalar or array | none | the second shape of the prior | A finite number above 0 |

- **Result:** a `double` (`single` when an input is `single`): the posterior median.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.physstats.fraction_median_bayes(3, 10, 1, 1));
```

Printed result:

```text
0.323804462585
```

- **Method:** It is the 0.5 quantile of the beta posterior.

### `fraction_interval_exact`

- **In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

- **Call:** `ricemath.physstats.fraction_interval_exact(k, n, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of successes | A whole number, 0 to n |
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of trials | A whole number, 1 to 4,294,967,295 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level | A number above 0 and below 1 |

- **Result:** a struct with the fields `lower` and `upper` (`single` when an input is `single`): the ends of the interval for the fraction, between 0 and 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.fraction_interval_exact(3, 10, 0.68);
fprintf('%.12g %.12g\n', r.lower, r.upper);
```

Printed result:

```text
0.142213276239 0.507402435795
```

- **Method:** It uses quantiles of the beta distribution.

### `fraction_interval_wilson`

- **In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

- **Call:** `ricemath.physstats.fraction_interval_wilson(k, n, cl)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of successes | A whole number, 0 to n |
| `n` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the number of trials | A whole number, 1 to 4,294,967,295 |
| `cl` | double or single, real, full array; scalar or array | none | the confidence level | A number above 0 and below 1 |

- **Result:** a struct with the fields `lower` and `upper` (`single` when an input is `single`): the ends of the interval for the fraction, between 0 and 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.fraction_interval_wilson(3, 10, 0.68);
fprintf('%.12g %.12g\n', r.lower, r.upper);
```

Printed result:

```text
0.179352475695 0.456645387544
```

- **Method:** It solves the score test for the fraction.

### `count_ratio_interval`

- **In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

- **Call:** `ricemath.physstats.count_ratio_interval(a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b)`.
- **Inputs:**
- `a`, `b`: the two counts. Whole numbers; `a + b` is 1 to 1,000,000. Both 0 is an error.
- `exposure_a`, `exposure_b`: the exposure of each count. Finite numbers above 0, in one unit.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `method`: 0 for exact, 1 for Wilson, 2 for Bayes (Perl also takes `exact`, `wilson`, `bayes`). `prior_a` and `prior_b` are the Bayes prior parameters, above 0.
- **Result:** a struct with `lower` and `upper`. A limit that does not exist is `NaN` and the kind is `absent_limit` (read it as `err.kind_name` with two outputs). With one output the `NaN` is returned and no error is raised.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`).

### `hardness_ratio_interval`

- **In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

- **Call:** `ricemath.physstats.hardness_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b)`.
- **Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` of `count_ratio_interval`.
- `exposure_hard`, `exposure_soft`, `cl`, `method`, `prior_a`, `prior_b`: as above.
- **Result:** a struct with `lower` and `upper`, from -1 to 1. No hardness limit is absent: when the rate ratio has no upper limit, `upper` is 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`).

The batch functions `onoff_profile_b_batch` and `batch_kernel` are in the Rust library only.
### `cash`

- **In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

- **Call:** `ricemath.physstats.cash(counts, model)`. Use the full name. Vectors must have the same length; the first vector sets it.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `counts` | double, real, full vector | events (count) | the observed count in each bin | Whole numbers from 0 to 4294967295 |
| `model` | double, real, full vector | events | the expected count in each bin | Real numbers; same length as `counts` |

- **Result:** one `double` value.
- **Errors:** a call with vectors of unequal length, or with a count that is not a whole number from 0 to 4294967295, stops with an error that names the bad input. Correct the input, then call again.
- **Example:**

```matlab
r = ricemath.physstats.cash([3 5 2], [2.5 4.0 2.0]);
```

- **Method:** It is 2 times the sum over the bins of the model count minus the observed count times the natural logarithm of the model count. A bin with an observed count of 0 adds 2 times its model count.

### `cstat`

- **In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

- **Call:** `ricemath.physstats.cstat(counts, model)`. Use the full name. Vectors must have the same length; the first vector sets it.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `counts` | double, real, full vector | events (count) | the observed count in each bin | Whole numbers from 0 to 4294967295 |
| `model` | double, real, full vector | events | the expected count in each bin | Real numbers; same length as `counts` |

- **Result:** one `double` value.
- **Errors:** a call with vectors of unequal length, or with a count that is not a whole number from 0 to 4294967295, stops with an error that names the bad input. Correct the input, then call again.
- **Example:**

```matlab
r = ricemath.physstats.cstat([3 5 2], [2.5 4.0 2.0]);
```

- **Method:** It is 2 times the sum over the bins of the model count minus the observed count plus the observed count times the natural logarithm of the observed count divided by the model count. It is 0 when the model equals the counts.

### `cstat_expected`

- **In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

- **Call:** `ricemath.physstats.cstat_expected(model)`. Use the full name.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | double, real, full vector | events | the expected count in each bin | Real numbers |

- **Result:** a `1x2` `double` array: the mean and the variance.
- **Errors:** a model that is not a real vector stops with an error that names the input. Correct the input, then call again.
- **Example:**

```matlab
r = ricemath.physstats.cstat_expected([2.5 4.0 2.0]);
```

- **Method:** It gives the mean and the variance of `cstat` when the counts follow the model.

### `wstat`

- **In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

- **Call:** `ricemath.physstats.wstat(on_counts, off_counts, model_signal, tau)`. Use the full name. The three vectors must have the same length; the first vector sets it.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `on_counts` | double, real, full vector | events (count) | the counts in the on region of each bin | Whole numbers from 0 to 4294967295 |
| `off_counts` | double, real, full vector | events (count) | the counts in the off region of each bin | Whole numbers from 0 to 4294967295 |
| `model_signal` | double, real, full vector | events | the expected signal in each bin | Real numbers; same length as `on_counts` |
| `tau` | double, real, scalar | ratio of the on and off exposures (dimensionless) | the ratio of the on and off exposures | A finite number above 0 |

- **Result:** one `double` value.
- **Errors:** a call with vectors of unequal length, or with a count that is not a whole number from 0 to 4294967295, stops with an error that names the bad input. Correct the input, then call again.
- **Example:**

```matlab
r = ricemath.physstats.wstat([3 5 2], [4 6 1], [0.5 1.0 0.2], 1.0);
```

- **Method:** It sums the on/off test statistic over the bins, which adds the unmodelled background of the off region.

<<<<<<< HEAD
=======
### `count_ratio_interval`

- **In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

- **Call:** `ricemath.physstats.count_ratio_interval(a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the first count | A whole number, 0 to 1,000,000; both counts are not 0 |
| `b` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the second count | A whole number, 0 to 1,000,000 |
| `exposure_a` | double or single, real, full array; scalar or array | one unit for both exposures | the exposure of the first count | A finite number above 0 |
| `exposure_b` | double or single, real, full array; scalar or array | one unit for both exposures | the exposure of the second count | A finite number above 0 |
| `cl` | double or single, real, full array; scalar or array | none | the central confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |
| `method` | numeric (double, single or an integer class), real, full array; scalar or array | none | the method: 0 is exact, 1 is Wilson, 2 is Bayes | A whole number, 0 to 2 |
| `prior_a` | double or single, real, full array; scalar or array | none | the first prior parameter of the Bayes method; the other methods ignore it | A finite number above 0 |
| `prior_b` | double or single, real, full array; scalar or array | none | the second prior parameter of the Bayes method; the other methods ignore it | A finite number above 0 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). The limits of `(a / exposure_a) / (b / exposure_b)`. Fields: `lower`, `upper`. The lower limit is 0 when `a` is 0.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`. The upper limit may not exist (`b` is 0 with the exact or the Wilson method). Then the call stops with the identifier `ricemath:physstats:absent_limit`, and it never returns 0 for the missing limit. With `[result, fault] = ...` the `result` is empty and `fault.kind_name` is `absent_limit`.
- **Example:**

```matlab
r = ricemath.physstats.count_ratio_interval(5, 2, 1, 1, 0.9, 0, 1, 1);
fprintf('lower=%.12g upper=%.12g\n', ...
        r.lower, r.upper);
```

Printed result:

```text
lower=0.518052919452 upper=17.7351873273
```

- **Method:** It takes the limits of the fraction `a / (a + b)` from the exact, Wilson or Bayes method and maps them to the ratio of the rates.

### `hardness_ratio_interval`

- **In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

- **Call:** `ricemath.physstats.hardness_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b)`. Use the full name. Add `single` to an input to get single precision.
- **Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hard` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the hard count | A whole number, 0 to 1,000,000; both counts are not 0 |
| `soft` | numeric (double, single or an integer class), real, full array; scalar or array | events (count) | the soft count | A whole number, 0 to 1,000,000 |
| `exposure_hard` | double or single, real, full array; scalar or array | one unit for both exposures | the exposure of the hard count | A finite number above 0 |
| `exposure_soft` | double or single, real, full array; scalar or array | one unit for both exposures | the exposure of the soft count | A finite number above 0 |
| `cl` | double or single, real, full array; scalar or array | none | the central confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |
| `method` | numeric (double, single or an integer class), real, full array; scalar or array | none | the method: 0 is exact, 1 is Wilson, 2 is Bayes | A whole number, 0 to 2 |
| `prior_a` | double or single, real, full array; scalar or array | none | the first prior parameter of the Bayes method; the other methods ignore it | A finite number above 0 |
| `prior_b` | double or single, real, full array; scalar or array | none | the second prior parameter of the Bayes method; the other methods ignore it | A finite number above 0 |

- **Result:** a scalar struct. Each field has the size of the broadcast inputs and class `double` (`single` when an input is `single`). The limits of the hardness ratio, both from -1 to 1. Fields: `lower`, `upper`. No limit is absent: when the upper limit of the rate ratio does not exist, `upper` is 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (identifier `ricemath:physstats:invalid_input`). Correct the input so that it is inside the limits. Catch it with `try ... catch err`, then read `err.identifier`, or use `[result, fault] = ...` and read `fault.kind_name`.
- **Example:**

```matlab
r = ricemath.physstats.hardness_ratio_interval(5, 2, 1, 1, 0.9, 0, 1, 1);
fprintf('lower=%.12g upper=%.12g\n', ...
        r.lower, r.upper);
```

Printed result:

```text
lower=-0.317477127689 upper=0.89324899906
```

- **Method:** It maps the limits of `count_ratio_interval` to `(r - 1) / (r + 1)`.

>>>>>>> 11121cf23757e06efe5b768877cd1626f4ab5ad2
Not in this language: onoff_profile_b_batch, batch_kernel

## Numbers with an uncertainty

Read the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) when an input is a measured number with a standard deviation (`std_dev`). Plain calls do not change.

## Release notes

Newest first. This is what a MATLAB or Octave user can see. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

- Unreleased: the MATLAB and Octave interface is in this repository, in no package registry. Build it from a checkout. It has all 30 functions, in double and single precision.
- Unreleased: the C library under the interface has 60 numerical entry points and three utilities. [Build them from a checkout](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md).
- Unreleased: a plain-language page for the library and for each function: [functions page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/functions.md).

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

## Technical notes

These notes are for people who work on the binding.

### Bits

The gateway preserves core f64/f32 bits, including signed zero, and `uint32` counts. Transcendentals use core `libm`; input conversions still round. Compare `num2hex` or `typecast`, since decimal output rounds.

### Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. It checks `python3 -I tools/matlab/gen_mex.py --check`, MISS_HIT (`mh_style matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/`), and gateway gcc, clang-tidy and cppcheck checks when available.
`run_tests.m` runs every `test_*.m`: fixture replay checks native Rust bits, statuses and error details in both precisions; `test_docs.m` checks source, output (reporting changed lines) and API names.
`test_pkg.m` builds, installs and loads in a child process with temporary prefixes/registries, checks double and single calls, then uninstalls and removes temporary folders. New tests finish within one minute.
Lint exceptions require `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

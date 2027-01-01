# pyrmathphysstats

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

This Python package gives you these functions. It is for people who write Python. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathphysstats
```

```python
import pyrmathphysstats
```

The package supports CPython 3.11 and later.
One `abi3` wheel serves all these Python versions on a platform.
Wheels are available for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with CPython 3.11 and later | `abi3` wheels | on PyPI |
| Any platform that has Rust (for example FreeBSD, riscv64 or ppc64le) | source package (`.tar.gz`) | build from source |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheels built with the `free-threaded` feature | build from source |

The wheel has no runtime dependency. It uses only the Python standard library.
For the build from source, read the [Python guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/python.md).

## Quick start

This program uses 10 observed events over a known background of 3.2 expected events.
It calculates the exact Poisson p-value and its one-sided Gaussian significance.
It also calculates an Asimov significance and a classical upper limit.

```python
import pyrmathphysstats as stats

p, z = stats.discovery_p_value(10, 3.2)
print(f"p = {p:.6e}")
print(f"Z = {z:.4f}")
print(f"Asimov Z = {stats.asimov_discovery_z(10, 100):.4f}")
print(f"upper limit = {stats.upper_limit(0, 0.9):.4f}")
```

Output:

```text
p = 1.761888e-03
Z = 2.9179
Asimov Z = 0.9840
upper limit = 2.3026
```

This program shows an error. A background of 0 is not allowed, so the call raises an exception.

```python
import pyrmathphysstats as stats

try:
    stats.discovery_p_value(10, 0.0)
except stats.InvalidInputError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.name, error.position, error.kind_name)
    print(error.reason)
```

Output:

```text
InvalidInputError True
b 1 invalid_input
must be above 0
```

## Functions

Each function has a section below. Each function also has an `_f32` form.

Functions that return several values give a plain Python `tuple`. The package has no result classes.

| Function | Call |
|---|---|
| [`normal_sf`](#normal_sf) | `normal_sf(z: float) -> float` |
| [`normal_cdf`](#normal_cdf) | `normal_cdf(z: float) -> float` |
| [`z_from_p`](#z_from_p) | `z_from_p(p: float) -> float` |
| [`poisson_pmf`](#poisson_pmf) | `poisson_pmf(n: int, mu: float) -> float` |
| [`poisson_cdf`](#poisson_cdf) | `poisson_cdf(n: int, mu: float) -> float` |
| [`poisson_sf`](#poisson_sf) | `poisson_sf(n: int, mu: float) -> float` |
| [`upper_limit`](#upper_limit) | `upper_limit(n: int, cl: float) -> float` |
| [`lower_limit`](#lower_limit) | `lower_limit(n: int, cl: float) -> float` |
| [`central_interval`](#central_interval) | `central_interval(n: int, cl: float) -> tuple[float, float]` |
| [`onoff_p_bi`](#onoff_p_bi) | `onoff_p_bi(n_on: int, n_off: int, tau: float) -> float` |
| [`onoff_z_bi`](#onoff_z_bi) | `onoff_z_bi(n_on: int, n_off: int, tau: float) -> float` |
| [`fc_gauss_acceptance`](#fc_gauss_acceptance) | `fc_gauss_acceptance(m: float, cl: float) -> tuple[float, float]` |
| [`fc_gauss_interval`](#fc_gauss_interval) | `fc_gauss_interval(x: float, cl: float) -> tuple[float, float]` |
| [`fc_gauss_interval_sigma`](#fc_gauss_interval_sigma) | `fc_gauss_interval_sigma(x: float, sigma: float, cl: float) -> tuple[float, float]` |
| [`asimov_discovery_z`](#asimov_discovery_z) | `asimov_discovery_z(s: float, b: float) -> float` |
| [`asimov_discovery_z_unc`](#asimov_discovery_z_unc) | `asimov_discovery_z_unc(s: float, b: float, sigma_b: float) -> float` |
| [`asimov_exclusion_z`](#asimov_exclusion_z) | `asimov_exclusion_z(s: float, b: float) -> float` |
| [`discovery_p_value`](#discovery_p_value) | `discovery_p_value(n: int, b: float) -> tuple[float, float]` |
| [`lr_discovery_z`](#lr_discovery_z) | `lr_discovery_z(n: int, b: float) -> float` |
| [`discovery_count`](#discovery_count) | `discovery_count(b: float, z: float) -> int` |
| [`cls_values`](#cls_values) | `cls_values(n: int, s: float, b: float) -> tuple[float, ...]` |
| [`cls_upper_limit`](#cls_upper_limit) | `cls_upper_limit(n: int, b: float, cl: float) -> float` |
| [`cls_expected_limits`](#cls_expected_limits) | `cls_expected_limits(b: float, cl: float) -> tuple[float, ...]` |
| [`fc_acceptance`](#fc_acceptance) | `fc_acceptance(mu: float, b: float, cl: float) -> tuple[float, ...]` |
| [`fc_interval`](#fc_interval) | `fc_interval(n: int, b: float, cl: float, step: float, mu_max: float) -> tuple[float, float]` |
| [`p_value_from_q`](#p_value_from_q) | `p_value_from_q(q: float) -> tuple[float, float]` |
| [`p_value_q_tilde`](#p_value_q_tilde) | `p_value_q_tilde(q: float, mu_over_sigma: float) -> tuple[float, float]` |
| [`cls_from_q`](#cls_from_q) | `cls_from_q(q: float, q_asimov: float) -> float` |
| [`expected_cls_limit`](#expected_cls_limit) | `expected_cls_limit(sigma: float, cl: float, n_sigma: float) -> float` |
| [`li_ma_z`](#li_ma_z) | `li_ma_z(n_on: int, n_off: int, alpha: float) -> float` |
| [`onoff_profile_b`](#onoff_profile_b) | `onoff_profile_b(n_on: int, n_off: int, tau: float, s: float) -> float` |
| [`onoff_q`](#onoff_q) | `onoff_q(n_on: int, n_off: int, tau: float, s: float) -> float` |
| [`gross_vitells_p_global`](#gross_vitells_p_global) | `gross_vitells_p_global(q: float, n_ref: float, q_ref: float) -> float` |
| [`trials_factor`](#trials_factor) | `trials_factor(q: float, n_ref: float, q_ref: float) -> float` |
| [`sidak_p_global`](#sidak_p_global) | `sidak_p_global(p_local: float, trials: float) -> float` |

The functions in each group:

- **Gaussian tails and significance:** A Gaussian (bell curve) tail tells how rare a result is.
- **Poisson probabilities:** A Poisson distribution describes how often rare events happen when you count them.
- **Classical Poisson limits:** These functions turn a count into a range for the true average. They use the classical (Garwood) method.
- **Asimov significance:** The Asimov method gives the expected significance of a search without running many trial experiments.
- **Observed count significance:** These functions judge a count that you really saw against a known background.
- **CLs method and expected bands:** CLs is a method to set a limit on a signal that does not claim too much when the data is low.
- **Feldman-Cousins Poisson intervals:** The Feldman-Cousins method builds a range for a signal that is never empty and never goes below zero.
- **Asymptotic profile likelihood:** These functions use the large-sample (asymptotic) formulas, so they need only a test statistic and no trial experiments.
- **On/off profile likelihood:** An on/off search counts events in a signal region (on) and in a background-only region (off).
- **Look-elsewhere corrections:** A search that looks in many places finds a chance peak more easily. These functions correct for that.

### `normal_sf`

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- **Call:** `normal_sf(z: float) -> float`
- **Float32 form:** `normal_sf_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `float` | standard deviations | the distance from the middle, in standard deviations. | Any number that is not NaN (not a number). |

**Result:** Python type `float`. The upper-tail probability, from 0 to 1.

**Errors:**

- `InvalidInputError` (also a `ValueError`): `z` is NaN. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.normal_sf(3.0))
```

Output:

```text
0.001349898031630093
```

**Method:** It uses the complementary error function, so small tails stay exact.

### `normal_cdf`

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:** `normal_cdf(z: float) -> float`
- **Float32 form:** `normal_cdf_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `float` | standard deviations | the distance from the middle, in standard deviations. | Any number that is not NaN. |

**Result:** Python type `float`. The lower-tail probability, from 0 to 1.

**Errors:**

- `InvalidInputError` (also a `ValueError`): `z` is NaN. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.normal_cdf(1.96))
```

Output:

```text
0.9750021048517795
```

**Method:** It uses the error function.

### `z_from_p`

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:** `z_from_p(p: float) -> float`
- **Float32 form:** `z_from_p_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none (a fraction) | the p-value (a probability). | No unit. At least the smallest normal number of the type, and below 1. |

**Result:** Python type `float`. The significance `z`, in standard deviations.

**Errors:**

- `InvalidInputError` (also a `ValueError`): `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.z_from_p(0.05))
```

Output:

```text
1.6448536269514724
```

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### `poisson_pmf`

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `poisson_pmf(n: int, mu: float) -> float`
- **Float32 form:** `poisson_pmf_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `mu` | `float` | events | the expected number of events. | An expected count (no unit). A finite number from 0 to 10,000,000. |

**Result:** Python type `float`. The probability of exactly `n` events, from 0 to 1.

**Errors:**

- `n` is above 1,000,000
- `InvalidInputError` (also a `ValueError`): `mu` is negative, not finite or above 10,000,000. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.poisson_pmf(10, 3.2))
```

Output:

```text
0.0012647200634353668
```

**Method:** It works in logarithms, so large counts do not overflow.

### `poisson_cdf`

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `poisson_cdf(n: int, mu: float) -> float`
- **Float32 form:** `poisson_cdf_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `mu` | `float` | events | the expected number of events. | An expected count (no unit). A finite number from 0 to 10,000,000. |

**Result:** Python type `float`. The probability of `n` events or fewer, from 0 to 1.

**Errors:**

- `n` is above 1,000,000
- `InvalidInputError` (also a `ValueError`): `mu` is negative, not finite or above 10,000,000. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.poisson_cdf(10, 3.2))
```

Output:

```text
0.9995028321952507
```

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `poisson_sf`

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `poisson_sf(n: int, mu: float) -> float`
- **Float32 form:** `poisson_sf_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `mu` | `float` | events | the expected number of events. | An expected count (no unit). A finite number from 0 to 10,000,000. |

**Result:** Python type `float`. The probability of `n` events or more, from 0 to 1.

**Errors:**

- `n` is above 1,000,000
- `InvalidInputError` (also a `ValueError`): `mu` is negative, not finite or above 10,000,000. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.poisson_sf(10, 3.2))
```

Output:

```text
0.0017618878681846266
```

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

### `upper_limit`

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:** `upper_limit(n: int, cl: float) -> float`
- **Float32 form:** `upper_limit_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `float`. The upper limit of the mean, as an expected count.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.upper_limit(0, 0.9))
```

Output:

```text
2.302585092994046
```

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `lower_limit`

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:** `lower_limit(n: int, cl: float) -> float`
- **Float32 form:** `lower_limit_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `float`. The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.lower_limit(5, 0.9))
```

Output:

```text
2.432591025962665
```

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `central_interval`

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:** `central_interval(n: int, cl: float) -> tuple[float, float]`
- **Float32 form:** `central_interval_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `tuple[float, float]`. A pair `[low, high]` of expected counts.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.central_interval(5, 0.9))
```

Output:

```text
(1.9701495680595305, 10.513034908741533)
```

**Method:** It puts half of the missing probability in each tail.

### `onoff_p_bi`

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:** `onoff_p_bi(n_on: int, n_off: int, tau: float) -> float`
- **Float32 form:** `onoff_p_bi_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | `int` | events | the events counted in the signal region. | A whole number, 0 to 1,000,000. |
| `n_off` | `int` | events | the events counted in the background region. | A whole number, 0 to 1,000,000. |
| `tau` | `float` | none (a ratio) | the size of the background region divided by the size of the signal region. | A finite number above 0. |

**Result:** Python type `float`. A probability from 0 to 1. For `n_on` of 0 it is 1.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError`: there is no value for the inputs. Check the inputs.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.onoff_p_bi(10, 3, 0.5))
```

Output:

```text
0.3224240006573321
```

**Method:** It sums the binomial tail through the regularized incomplete beta function with `1 / (1 + tau)`.

### `onoff_z_bi`

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:** `onoff_z_bi(n_on: int, n_off: int, tau: float) -> float`
- **Float32 form:** `onoff_z_bi_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | `int` | events | the events counted in the signal region. | A whole number, 1 to 1,000,000. |
| `n_off` | `int` | events | the events counted in the background region. | A whole number, 0 to 1,000,000. |
| `tau` | `float` | none (a ratio) | the size of the background region divided by the size of the signal region. | A finite number above 0. |

**Result:** Python type `float`. The significance Z in standard deviations. A deficit gives a negative value.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError`: there is no value for the inputs. Check the inputs.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.onoff_z_bi(10, 3, 0.5))
```

Output:

```text
0.46093115141111807
```

**Method:** It turns the smaller tail of the p-value into Z with the inverse error function.

### `fc_gauss_acceptance`

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:** `fc_gauss_acceptance(m: float, cl: float) -> tuple[float, float]`
- **Float32 form:** `fc_gauss_acceptance_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `float` | standard deviations | the true mean. | A finite number at least 0. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `tuple[float, float]`. A pair `(low, high)` of measured values.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError`: there is no value for the inputs. Check the inputs.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.fc_gauss_acceptance(0.5, 0.9))
```

Output:

```text
(-1.6480841059877571, 1.8777097321234821)
```

**Method:** It orders the measured values by the likelihood ratio and takes them until the range holds `cl`.

### `fc_gauss_interval`

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:** `fc_gauss_interval(x: float, cl: float) -> tuple[float, float]`
- **Float32 form:** `fc_gauss_interval_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | standard deviations | the measured value. | A finite number. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `tuple[float, float]`. A pair `(low, high)` for the mean.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError`: there is no value for the inputs. Check the inputs.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.fc_gauss_interval(1.0, 0.9))
```

Output:

```text
(0.0, 2.6448536269514724)
```

**Method:** It finds the means whose acceptance range holds `x`.

### `fc_gauss_interval_sigma`

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:** `fc_gauss_interval_sigma(x: float, sigma: float, cl: float) -> tuple[float, float]`
- **Float32 form:** `fc_gauss_interval_sigma_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | same as `sigma` | the measured value. | A finite number. |
| `sigma` | `float` | same as `x` | the standard deviation of the measurement. | A finite number above 0. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `tuple[float, float]`. A pair `(low, high)` for the mean, in the unit of `x`.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError`: there is no value for the inputs. Check the inputs.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.fc_gauss_interval_sigma(2.0, 2.0, 0.9))
```

Output:

```text
(0.0, 5.289707253902945)
```

**Method:** It divides `x` by `sigma`, builds the interval, and multiplies the ends by `sigma`.

### `asimov_discovery_z`

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:** `asimov_discovery_z(s: float, b: float) -> float`
- **Float32 form:** `asimov_discovery_z_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `float` | events | the expected signal count. | No unit. A finite number, 0 or more. |
| `b` | `float` | events | the expected background count. | No unit. A finite number above 0. |

**Result:** Python type `float`. The expected discovery significance, in standard deviations.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `s / b` is not finite

**Example:**

```python
import pyrmathphysstats as stats

print(stats.asimov_discovery_z(10, 100))
```

Output:

```text
0.9839916447569407
```

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### `asimov_discovery_z_unc`

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:** `asimov_discovery_z_unc(s: float, b: float, sigma_b: float) -> float`
- **Float32 form:** `asimov_discovery_z_unc_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `float` | events | the expected signal count. | No unit. A finite number, 0 or more. |
| `b` | `float` | events | the expected background count. | No unit. A finite number above 0. |
| `sigma_b` | `float` | events | the uncertainty of the background count. | No unit. A finite number, 0 or more. |

**Result:** Python type `float`. The expected discovery significance, in standard deviations.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.asimov_discovery_z_unc(10, 100, 10))
```

Output:

```text
0.6901960632965304
```

**Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `asimov_exclusion_z`

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:** `asimov_exclusion_z(s: float, b: float) -> float`
- **Float32 form:** `asimov_exclusion_z_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `float` | events | the expected signal count. | No unit. A finite number, 0 or more. |
| `b` | `float` | events | the expected background count. | No unit. A finite number above 0. |

**Result:** Python type `float`. The expected exclusion significance, in standard deviations.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `s / b` is not finite

**Example:**

```python
import pyrmathphysstats as stats

print(stats.asimov_exclusion_z(10, 100))
```

Output:

```text
0.9684854356855493
```

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### `discovery_p_value`

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:** `discovery_p_value(n: int, b: float) -> tuple[float, float]`
- **Float32 form:** `discovery_p_value_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 1 to 1,000,000. |
| `b` | `float` | events | the expected background count. | No unit. A finite number above 0, up to 10,000,000. |

**Result:** Python type `tuple[float, float]`. A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the p-value is too small for the type or is not below 1. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.discovery_p_value(10, 3.2))
```

Output:

```text
(0.0017618878681846266, 2.9179174945057804)
```

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `lr_discovery_z`

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:** `lr_discovery_z(n: int, b: float) -> float`
- **Float32 form:** `lr_discovery_z_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `b` | `float` | events | the expected background count. | No unit. A finite number above 0, up to 10,000,000. |

**Result:** Python type `float`. The significance in standard deviations. It is negative when `n` is below `b`.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.lr_discovery_z(10, 3.2))
```

Output:

```text
3.0312844907344636
```

**Method:** It uses the signed square root of the likelihood ratio test statistic.

### `discovery_count`

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:** `discovery_count(b: float, z: float) -> int`
- **Float32 form:** `discovery_count_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `float` | events | the expected background count. | No unit. A finite number above 0, up to 10,000,000. |
| `z` | `float` | standard deviations | the significance you want, in standard deviations. | A finite number above 0. |

**Result:** Python type `int`. The smallest whole count that reaches the significance.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the count would pass 1,000,000. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.discovery_count(3.2, 5.0))
```

Output:

```text
17
```

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### `cls_values`

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:** `cls_values(n: int, s: float, b: float) -> tuple[float, ...]`
- **Float32 form:** `cls_values_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `s` | `float` | events | the expected signal count. | No unit. A finite number, 0 or more. |
| `b` | `float` | events | the expected background count. | An expected count (no unit). A finite number from 0 to 10,000,000. |

The sum `s + b` must also be at most 10,000,000.

**Result:** Python type `tuple[float, ...]`. Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): `CLb` is too small for the type. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.cls_values(3, 2.0, 1.5))
```

Output:

```text
(0.5366326679007849, 0.9343575456215499, 0.5743333164220428)
```

**Method:** It takes Poisson lower-tail sums and divides them.

### `cls_upper_limit`

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:** `cls_upper_limit(n: int, b: float, cl: float) -> float`
- **Float32 form:** `cls_upper_limit_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `b` | `float` | events | the expected background count. | An expected count (no unit). A finite number from 0 to 10,000,000. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `float`. The upper limit of the signal, as an expected count.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the search for the root fails. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.cls_upper_limit(3, 1.5, 0.95))
```

Output:

```text
6.355197440378502
```

**Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `cls_expected_limits`

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:** `cls_expected_limits(b: float, cl: float) -> tuple[float, ...]`
- **Float32 form:** `cls_expected_limits_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `float` | events | the expected background count. | No unit. A finite number above 0, up to 10,000,000. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `tuple[float, ...]`. Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): a quantile count passes 1,000,000 or the root search fails. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.cls_expected_limits(1.5, 0.95))
```

Output:

```text
(2.99573227355399, 2.99573227355399, 3.942332151579327, 6.355197440378502, 7.683774166991116)
```

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### `fc_acceptance`

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:** `fc_acceptance(mu: float, b: float, cl: float) -> tuple[float, ...]`
- **Float32 form:** `fc_acceptance_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `float` | events | the signal mean you test. | An expected count (no unit). A finite number from 0 to 10,000,000. |
| `b` | `float` | events | the expected background count. | An expected count (no unit). A finite number from 0 to 10,000,000. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |

**Result:** Python type `tuple[float, ...]`. A pair `[low, high]` of whole counts. Counts between them are accepted.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. The sum `mu + b` must also be at most 10,000,000. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.fc_acceptance(2.0, 1.0, 0.9))
```

Output:

```text
(1, 6)
```

**Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `fc_interval`

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:** `fc_interval(n: int, b: float, cl: float, step: float, mu_max: float) -> tuple[float, float]`
- **Float32 form:** `fc_interval_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | events | the number of events you counted. | A whole number, 0 to 1,000,000. |
| `b` | `float` | events | the expected background count. | An expected count (no unit). A finite number from 0 to 10,000,000. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
| `step` | `float` | none | the spacing of the signal values to try. | A finite number above 0. |
| `mu_max` | `float` | none | the largest signal value to try. | A finite number, 0 or more. `mu_max / step` must be at most 1,000,000. |

**Result:** Python type `tuple[float, float]`. A pair `[low, high]` of signal values on the grid.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.fc_interval(3, 1.0, 0.9, 0.01, 15.0))
```

Output:

```text
(0.11, 6.42)
```

**Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

### `p_value_from_q`

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:** `p_value_from_q(q: float) -> tuple[float, float]`
- **Float32 form:** `p_value_from_q_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `float` | none | the test statistic. | No unit. A finite number, 0 or more. |

**Result:** Python type `tuple[float, float]`. A pair `[p, z]`: the p-value and the significance in standard deviations.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.p_value_from_q(9.0))
```

Output:

```text
(0.001349898031630093, 3.0)
```

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `p_value_q_tilde`

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:** `p_value_q_tilde(q: float, mu_over_sigma: float) -> tuple[float, float]`
- **Float32 form:** `p_value_q_tilde_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `float` | none | the test statistic. | No unit. A finite number, 0 or more. |
| `mu_over_sigma` | `float` | none | the tested signal divided by its spread. | No unit. A finite number above 0. |

**Result:** Python type `tuple[float, float]`. A pair `[p, z]`: the p-value and the significance in standard deviations.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.p_value_q_tilde(9.0, 1.0))
```

Output:

```text
(2.8665157187919365e-07, 5.0)
```

**Method:** It uses the asymptotic formula with a boundary at zero signal.

### `cls_from_q`

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:** `cls_from_q(q: float, q_asimov: float) -> float`
- **Float32 form:** `cls_from_q_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `float` | none | the test statistic of the data. | A finite number, 0 or more. |
| `q_asimov` | `float` | none | the test statistic of the Asimov data. | A finite number, 0 or more. |

**Result:** Python type `float`. CLs, a number from 0 to 1.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.cls_from_q(4.0, 9.0))
```

Output:

```text
0.027040202074698386
```

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `expected_cls_limit`

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:** `expected_cls_limit(sigma: float, cl: float, n_sigma: float) -> float`
- **Float32 form:** `expected_cls_limit_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `float` | none | the spread of the signal estimate. | A finite number above 0. |
| `cl` | `float` | none (a fraction) | the confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
| `n_sigma` | `float` | standard deviations | the band, in standard deviations from the median (0 is the median). | A finite number. |

**Result:** Python type `float`. The expected limit, in the unit of `sigma`.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the p-value is outside the normal range. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.expected_cls_limit(1.0, 0.95, 0.0))
```

Output:

```text
1.9599639845400536
```

**Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### `li_ma_z`

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:** `li_ma_z(n_on: int, n_off: int, alpha: float) -> float`
- **Float32 form:** `li_ma_z_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | `int` | events | the count in the signal region. | A whole number, 0 to 1,000,000. |
| `n_off` | `int` | events | the count in the control region. | A whole number, 0 to 1,000,000. |
| `alpha` | `float` | none | the ratio of the exposure of the signal region to that of the control region. | A finite number above 0. |

**Result:** Python type `float`. The significance in standard deviations. It is 0 when both counts are 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.li_ma_z(25, 100, 0.2))
```

Output:

```text
0.9755403300974828
```

**Method:** It uses the signed square root of the likelihood ratio (equation 17 of Li and Ma).

### `onoff_profile_b`

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:** `onoff_profile_b(n_on: int, n_off: int, tau: float, s: float) -> float`
- **Float32 form:** `onoff_profile_b_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | `int` | events | the count in the signal region. | A whole number, 0 to 1,000,000. |
| `n_off` | `int` | events | the count in the control region. | A whole number, 0 to 1,000,000. |
| `tau` | `float` | none | the ratio of the control exposure to the signal exposure. | A finite number above 0. |
| `s` | `float` | events | the fixed signal count. | No unit. A finite number, 0 or more. |

**Result:** Python type `float`. The fitted background in the signal region, as an expected count.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.onoff_profile_b(25, 100, 5.0, 3.0))
```

Output:

```text
20.296778460688923
```

**Method:** It solves a quadratic equation in closed form.

### `onoff_q`

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:** `onoff_q(n_on: int, n_off: int, tau: float, s: float) -> float`
- **Float32 form:** `onoff_q_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | `int` | events | the count in the signal region. | A whole number, 0 to 1,000,000. |
| `n_off` | `int` | events | the count in the control region. | A whole number, 0 to 1,000,000. |
| `tau` | `float` | none | the ratio of the control exposure to the signal exposure. | A finite number above 0. |
| `s` | `float` | events | the signal count to test. | No unit. A finite number, 0 or more. |

**Result:** Python type `float`. The test statistic `q`, 0 or more.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.onoff_q(25, 100, 5.0, 3.0))
```

Output:

```text
0.14339771907776364
```

**Method:** It compares the likelihood at the fitted background with the best fit.

### `gross_vitells_p_global`

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:** `gross_vitells_p_global(q: float, n_ref: float, q_ref: float) -> float`
- **Float32 form:** `gross_vitells_p_global_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `float` | none | the test statistic of the peak. | A finite number, 0 or more. |
| `n_ref` | `float` | none | the expected number of up-crossings at the level `q_ref`. | A finite number, 0 or more. |
| `q_ref` | `float` | none | the reference level. | A finite number, 0 or more. |

**Result:** Python type `float`. The global p-value bound. It is not cut at 1.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.gross_vitells_p_global(9.0, 3.0, 1.0))
```

Output:

```text
0.056296814697832626
```

**Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `trials_factor`

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:** `trials_factor(q: float, n_ref: float, q_ref: float) -> float`
- **Float32 form:** `trials_factor_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `float` | none | the test statistic of the peak. | A finite number, 0 or more. |
| `n_ref` | `float` | none | the expected number of up-crossings at the level `q_ref`. | A finite number, 0 or more. |
| `q_ref` | `float` | none | the reference level. | A finite number, 0 or more. |

**Result:** Python type `float`. The ratio of the global p-value to the local p-value.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.
- `NoValueError` (also an `ArithmeticError`): the local p-value is too small for the type. Change the inputs so that the result exists.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.trials_factor(9.0, 3.0, 1.0))
```

Output:

```text
41.70449424972523
```

**Method:** It divides `gross_vitells_p_global` by the local p-value.

### `sidak_p_global`

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:** `sidak_p_global(p_local: float, trials: float) -> float`
- **Float32 form:** `sidak_p_global_f32` has the same inputs. It rounds them to 32-bit floats first.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p_local` | `float` | none (a fraction) | the local p-value. | A finite number from 0 to 1. |
| `trials` | `float` | none | the number of independent trials. | A finite number, 1 or more. |

**Result:** Python type `float`. The global p-value, from 0 to 1.

**Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its allowed range or is not a finite number. Give inputs inside the limits of the table.

**Example:**

```python
import pyrmathphysstats as stats

print(stats.sidak_p_global(0.01, 5))
```

Output:

```text
0.049009950100000005
```

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

### beta_cdf

```python
beta_cdf(x, a, b) -> float
```

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:** `x` from 0 to 1; the shapes `a` and `b`, finite and above 0.

**Result:** A probability from 0 to 1. Each function here also has a `_f32` form.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### beta_quantile

```python
beta_quantile(p, a, b) -> float
```

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:** `p` from 0 to 1; the shapes `a` and `b`, finite and above 0.

**Result:** A number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### fraction_interval_bayes

```python
fraction_interval_bayes(k, n, cl, prior_a=1.0, prior_b=1.0) -> tuple[float, float]
```

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1; the prior shapes, above 0 (1 and 1 is a uniform prior).

**Result:** A pair `(lower, upper)` of fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### fraction_median_bayes

```python
fraction_median_bayes(k, n, prior_a=1.0, prior_b=1.0) -> float
```

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:** as for `fraction_interval_bayes`, without `cl`.

**Result:** A fraction from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### fraction_interval_exact

```python
fraction_interval_exact(k, n, cl) -> tuple[float, float]
```

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1.

**Result:** A pair `(lower, upper)` of fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### fraction_interval_wilson

```python
fraction_interval_wilson(k, n, cl) -> tuple[float, float]
```

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1.

**Result:** A pair `(lower, upper)` of fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### count_ratio_interval

```python
count_ratio_interval(a, b, exposure_a, exposure_b, cl, method="exact", prior_a=0.5, prior_b=0.5) -> RatioInterval
```

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Inputs:** `a` and `b` whole counts; exposures above 0; `cl` above 0 and below 1; `method` `"exact"`, `"wilson"` or `"bayes"` (or 0, 1, 2); priors above 0, used by `"bayes"` only.

**Result:** A named tuple `(low, high, kind)`. The upper limit may not exist, for example when `b` is 0. Then `high` is `None` and `kind` is `"absent_limit"`. It is never a large number. Otherwise `kind` is `"ok"`.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### hardness_ratio_interval

```python
hardness_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method="exact", prior_a=0.5, prior_b=0.5) -> RatioInterval
```

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:** as for `count_ratio_interval`.

**Result:** A named tuple `(low, high, kind)` inside -1 to 1. Both limits always exist, so `kind` is `"ok"`.

**It fails when:** an input is outside its allowed range or is not a finite number (`InvalidInputError`).

### cash

```python
cash(counts, model) -> float
```

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:** `counts`, a list of whole numbers 0 to 1,000,000; `model`, the expected counts, each above 0, the same length.

**Result:** The Cash statistic.

**It fails when:** an input is outside its allowed range (`InvalidInputError`), or the lists differ in length (`ValueError`).

### cstat

```python
cstat(counts, model) -> float
```

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:** as for `cash`.

**Result:** The C statistic.

**It fails when:** as for `cash`.

### cstat_expected

```python
cstat_expected(model) -> tuple[float, float]
```

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:** `model`, the expected counts, each above 0 and at most 900,000.

**Result:** A pair `(mean, variance)`.

**It fails when:** an input is outside its allowed range (`InvalidInputError`).

### wstat

```python
wstat(on_counts, off_counts, tau, model_signal) -> float
```

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:** `on_counts` and `off_counts`, whole numbers 0 to 1,000,000, the same length; `tau`, the off exposure divided by the on exposure, above 0; `model_signal`, 0 or more per bin.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range (`InvalidInputError`), or the lists differ in length (`ValueError`).

The functions of this block are in the ctypes layer of the package. The compiled pyo3 module does not have them yet, so they are missing when that module is installed.

## Numbers with uncertainty

The calls above take plain numbers and give plain numbers. This section shows the same
functions with a number that has an uncertainty. Plain calls do not change: they keep their
signatures, errors and result bits, and the package does not import any uncertainty package for them.

An uncertain input is any object with a `nominal` and a `std_dev` attribute. You can take it from
the `pyrmathuncertain` package or write your own. The function name and the order of the inputs are the same.
The result is built with the arithmetic of your object, so its `std_dev` carries the propagated uncertainty.
This program shows both calls side by side. Here `Measured` is a small object with one independent source.

```python
import pyrmathphysstats as stats


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def _lift(self, other):
        return other if isinstance(other, Measured) else Measured(other, 0.0)

    def __add__(self, other):
        other = self._lift(other)
        return Measured(self.nominal + other.nominal, self.std_dev + other.std_dev)

    __radd__ = __add__

    def __sub__(self, other):
        other = self._lift(other)
        return Measured(self.nominal - other.nominal, self.std_dev - other.std_dev)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, factor * self.std_dev)


plain = stats.asimov_discovery_z(10, 100)
uncertain = stats.asimov_discovery_z(Measured(10, 0.5), 100)
print(f"plain     Z = {plain:.6f}")
print(f"uncertain Z = {uncertain.nominal:.6f} +/- {abs(uncertain.std_dev):.6f}")
```

Output:

```text
plain     Z = 0.983992
uncertain Z = 0.983992 +/- 0.048430
```

The nominal value of the uncertain call has the same bits as the plain call. If you use one uncertain
input in two calls and subtract the results, the `std_dev` is that of the combined derivative, not that of two
independent values. Where the C function gives an error, the call raises the same error classes as above
with the name of the input or `std_dev`. Near a corner or an input limit it gives the full result and emits
`NearLimitWarning`, with the name of the input. Counts must stay plain numbers. The in-scope functions are
listed on [the scope page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/uncertainty-scope.md).

## Errors

Each numerical failure raises a subclass of `PhysStatsError`.
`PhysStatsError` derives from `Exception`.

- `InvalidInputError` (also a `ValueError`): an argument is outside its domain.
- `NoValueError` (also an `ArithmeticError`): valid inputs have no representable result.
- `NullPointerError`: a failure at the C boundary.
- `PanicError` (also an `ArithmeticError`): the Rust core stopped with a panic.
- `UnknownError`: an error kind that the package does not know.

Each exception has these attributes:

- `status`: the full error code.
- `kind`: the error kind as a number.
- `kind_name`: the error kind as text.
- `name`: the name of the argument that failed. It can be empty.
- `reason`: why the call failed.
- `position`: the position of the argument, counted from 0. It is `None` when no argument is the cause.

This code catches an error and reads these attributes:

```python
import pyrmathphysstats as stats

try:
    stats.normal_sf(float("nan"))
except stats.PhysStatsError as error:
    print(f"status={error.status} kind={error.kind} kind_name={error.kind_name}")
    print(f"name={error.name} position={error.position}")
    print(f"reason={error.reason}")
```

Output:

```text
status=257 kind=1 kind_name=invalid_input
name=z position=0
reason=must not be NaN
```

A count that is not a whole number, or is out of range, raises `ValueError` before the call.
A wrong argument name or a wrong number of arguments raises `TypeError`.
If the package cannot load its native library, it raises `LibraryNotFoundError` (an `OSError`).

## Number types

Keep the same function name and choose the input types you need. With Python `float`
real inputs, the function uses 64-bit arithmetic and keeps the same results as before.
An `int` or `fractions.Fraction` selects the rounded ratio form. A `float` beside it
uses the plain form after each integer is checked. An integer must fit exactly in a
64-bit float: `2**53 + 1` raises `ValueError`. Fractions are rounded once to 64 bits.
All ratio forms in the current list have rounded results; none returns an exact
`Fraction`. An exact result, when available in the list, has type `fractions.Fraction`.
`Fraction(1, 0)` raises `ZeroDivisionError` before the function is called.

```python
from fractions import Fraction
import pyrmathphysstats as stats

print(stats.normal_sf(0.1))
print(stats.normal_sf(0))
print(stats.normal_sf(Fraction(1, 10)))
```

Output:

```text
0.460172162722971
0.5
0.460172162722971
```

When every real input is `numpy.float32`, the same name uses 32-bit arithmetic.
The package does not import numpy. Import it yourself to use this form.

```python
import numpy as np
import pyrmathphysstats as stats

print(stats.normal_sf(np.float32(0.1)))
```

Output:

```text
0.460172176361084
```

The existing `_f32` names also select 32-bit arithmetic. They return Python floats
and refuse finite inputs above the range of `f32`. Counts remain unsigned 32-bit
integers; whole-valued Python floats are also accepted as counts. `bool` is refused.
`discovery_count` returns an `int`; `fc_acceptance` returns two integers.
Other current results are floats or tuples of floats.

The list functions `cash`, `cstat`, `cstat_expected` and `wstat` use the same
selection for their real list entries. Python prepares the input buffers; the
library does not allocate. The additional C bindings load on demand in a wheel.
The Rust batch functions `onoff_profile_b_batch` and `batch_kernel` have no Python
forms: the present binding has no caller-supplied output buffer or kernel selector.

## Accuracy

The library was compared with high-precision reference values for 30 functions, in both float types.
The reference values came from 60-digit arithmetic in mpmath, and from scipy and numpy where they have the function.
An error is measured in units of the float rounding step times the size of the result.
The largest error found was 3095000000.0 such units for 64-bit floats and 8389000.0 for 32-bit floats.
These numbers are measured errors. They are not a promise for all inputs.
The Python package returns the same bits as the Rust core.
See the [validation report](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/validation-report.json).

The batch functions `onoff_profile_b_batch` and `batch_kernel` are in the Rust library only.
Not in this language: onoff_profile_b_batch, batch_kernel

## More on numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

The newest release is first.

### Unreleased

- New: `onoff_p_bi`, `onoff_z_bi`, `fc_gauss_acceptance`, `fc_gauss_interval` and `fc_gauss_interval_sigma`.

### Python 0.1.2 (2026-12-14)

- This page now explains each function, its inputs, its result and its errors.

### Python 0.1.1 (2026-12-11)

- First release of the package `pyrmathphysstats` on PyPI.
- It calls the same 30 functions as the Rust crate, with 64-bit and 32-bit float values.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

## Help

To report a problem or ask a question, use the [issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

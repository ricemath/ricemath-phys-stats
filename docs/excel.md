# PHYSSTATS, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

In Excel you call each function as a formula in a cell, for example `=PHYSSTATS.NORMAL_SF(3)`. There are two add-ins: an Office add-in and an XLL. Both give the same 30 functions with the same names. The Office add-in also has more: `ONOFF_P_BI`, `ONOFF_Z_BI`, `FC_GAUSS_ACCEPTANCE`, `FC_GAUSS_INTERVAL`, `FC_GAUSS_INTERVAL_SIGMA`, `BETA_CDF`, `BETA_QUANTILE`, `FRACTION_INTERVAL_BAYES`, `FRACTION_MEDIAN_BAYES`, `FRACTION_INTERVAL_EXACT`, `FRACTION_INTERVAL_WILSON`, `CASH`, `CSTAT`, `CSTAT_EXPECTED`, `WSTAT`, `COUNT_RATIO_INTERVAL` and `HARDNESS_RATIO_INTERVAL`. The XLL does not have them.

## Install

```sh
npm install @ricemath/phys-stats@0.1.2
```

If the registry does not have this version, build the add-in from a checkout. Choose one route. Do not load both at once, because the names would clash.

| | Office add-in | XLL |
|---|---|---|
| What it is | A web add-in (Office.js) with a WebAssembly module. | A native Windows add-in file (`.xll`). |
| Excel | Excel on the web, on Mac and on Windows, where custom functions work. | 64-bit Excel for Windows only. |
| Needs | A local web server on `https://localhost:3000`. | No web server. |
| Choose it when | You use a Mac or the web, or you cannot use an XLL. | You use Windows desktop Excel and want the fast route for large sheets. |
| Install steps | Below. | The [XLL page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel-xll.md). |

Supported inputs and results are numbers in double precision. The import line is the formula name `PHYSSTATS.<ID>`; Excel has no other import.

### Install the Office add-in

Do these steps by hand on your computer. Use an Excel
host that supports custom functions and SharedRuntime 1.1. The manifest's
`https://localhost:3000` URLs are placeholders for local development; no service
is deployed by this repository.

1. Install the Rust wasm target and build the module as described in
   [docs/wasm.md](wasm.md). Copy the resulting module to
   `target/wasm/ricemath_phys_stats_wasm.wasm`.
2. With `tsc` on PATH, run from the repository root:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build checks metadata and the manifest, compiles TypeScript and preserves
   the `excel/` and `wasm/js/` layout. Verify that
   `target/excel/dist/excel/src/ricemath_phys_stats_wasm.wasm` exists: a build
   without the input module prints a skip and cannot calculate in Excel.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted
   certificate, preserving those paths. Office.js loads from its hosted URL.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Host menus and sideload availability
   depend on the Excel installation and organization policy.
5. Enter `=PHYSSTATS.NORMAL_SF(3)` in a cell. Leave adjacent columns empty for
   functions with spilled results.

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
command is a check that you can run.

### Install the XLL

Build it with the steps on the [XLL page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel-xll.md). Then copy `ricemath_physstats.xll` to a trusted folder on Windows, unblock the file, and add it in **File > Options > Add-ins > Excel Add-ins > Go > Browse**. The XLL page has every step. The XLL is not signed. Only unblock a file whose origin you trust.

## Quick start

From the repository root with Node 22 or later, run:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_phys_stats_wasm.wasm
```

The first argument is the module path. This table shows five formulas from
different modules with 12 significant digits, then two deliberate error cells.
`|` separates adjacent spilled cells. Error text follows the cell code to show
what the user reads on hover. Node uses the engine's default error factory to
render that code and message; Excel installs `CustomFunctions.Error` instead.

<!-- expected output of excel/examples/example.ts -->
```text
=PHYSSTATS.NORMAL_SF(3) = 0.00134989803163
=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100) = 0.983991644757
=PHYSSTATS.POISSON_PMF(10,3.2) = 0.00126472006344
=PHYSSTATS.DISCOVERY_P_VALUE(10,3.2) = 0.00176188786818 | 2.91791749451
=PHYSSTATS.SIDAK_P_GLOBAL(0.01,5) = 0.0490099501000
=PHYSSTATS.ASIMOV_DISCOVERY_Z(1,0) = #NUM! b: must be above 0
=PHYSSTATS.POISSON_PMF(1.5,3.2) = #VALUE! bad_call: : count must be integral
```

The first five lines get results. The last two lines show errors. The cell shows `#NUM!` or `#VALUE!`. Hover over the cell to read the text after the code.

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

Use the namespace `PHYSSTATS`, for example `=PHYSSTATS.NORMAL_SF(3)`.
All calculations use double precision (`f64`) through the WebAssembly wrapper.
Probabilities and confidence levels are dimensionless; Gaussian significances
are in standard deviations. Event counts are whole numbers from 0 to 1,000,000.
All inputs must be finite unless the table explicitly allows infinity.
A Poisson mean is at most 10,000,000, including combined signal and background
means where checked by the core. Signal and background inputs are expected
counts, not measured rates. Ranges below include both endpoints when shown as
`[a, b]`; parentheses exclude endpoints. Rust names are root crate exports.

These are the 35 functions of the Office add-in. Select a name to read its section.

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
| [`onoff_p_bi`](#onoff_p_bi) | Gives you the chance of a count this high or higher in an on/off measurement, by the binomial method. |
| [`onoff_z_bi`](#onoff_z_bi) | Gives you the significance of an on/off measurement, by the binomial method. |
| [`fc_gauss_acceptance`](#fc_gauss_acceptance) | Gives you the Feldman-Cousins acceptance range of a Gaussian measurement for a true mean. |
| [`fc_gauss_interval`](#fc_gauss_interval) | Gives you the Feldman-Cousins interval of the true mean for a Gaussian measurement. |
| [`fc_gauss_interval_sigma`](#fc_gauss_interval_sigma) | Gives you the same interval when the standard deviation is not 1. |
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

- **Call:** type `=PHYSSTATS.NORMAL_SF(z)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | number, from one cell or typed in | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN (not a number) |

- **Result:** one number in one cell. The upper-tail probability, from 0 to 1.
- **Errors:** it fails when `z` is NaN (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.NORMAL_SF(3) = 0.00134989803163
```

- **Method:** It uses the complementary error function, so small tails stay exact.

### `normal_cdf`

- **In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:** type `=PHYSSTATS.NORMAL_CDF(z)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | number, from one cell or typed in | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN |

- **Result:** one number in one cell. The lower-tail probability, from 0 to 1.
- **Errors:** it fails when `z` is NaN (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.NORMAL_CDF(3) = 0.998650101968
```

- **Method:** It uses the error function.

### `z_from_p`

- **In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:** type `=PHYSSTATS.Z_FROM_P(p)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number, from one cell or typed in | none | the p-value (a probability) | At least the smallest normal number of the type, and below 1 |

- **Result:** one number in one cell. The significance `z`, in standard deviations.
- **Errors:** it fails when `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.Z_FROM_P(0.05) = 1.64485362695
```

- **Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

**Poisson probabilities**

### `poisson_pmf`

- **In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:** type `=PHYSSTATS.POISSON_PMF(n, mu)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `mu` | number, from one cell or typed in | none (expected count) | the expected number of events | A finite number from 0 to 10,000,000 |

- **Result:** one number in one cell. The probability of exactly `n` events, from 0 to 1.
- **Errors:** it fails when `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.POISSON_PMF(10,3.2) = 0.00126472006344
```

- **Method:** It works in logarithms, so large counts do not overflow.

### `poisson_cdf`

- **In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:** type `=PHYSSTATS.POISSON_CDF(n, mu)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `mu` | number, from one cell or typed in | none (expected count) | the expected number of events | A finite number from 0 to 10,000,000 |

- **Result:** one number in one cell. The probability of `n` events or fewer, from 0 to 1.
- **Errors:** it fails when `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.POISSON_CDF(10,3.2) = 0.999502832195
```

- **Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `poisson_sf`

- **In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:** type `=PHYSSTATS.POISSON_SF(n, mu)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `mu` | number, from one cell or typed in | none (expected count) | the expected number of events | A finite number from 0 to 10,000,000 |

- **Result:** one number in one cell. The probability of `n` events or more, from 0 to 1.
- **Errors:** it fails when `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.POISSON_SF(10,3.2) = 0.00176188786818
```

- **Method:** It uses the upper tail directly, so a small tail keeps its digits.

**Classical Poisson limits**

### `upper_limit`

- **In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:** type `=PHYSSTATS.UPPER_LIMIT(n, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one number in one cell. The upper limit of the mean, as an expected count.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.UPPER_LIMIT(5,0.9) = 9.27467389335
```

- **Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `lower_limit`

- **In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:** type `=PHYSSTATS.LOWER_LIMIT(n, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one number in one cell. The lower limit of the mean, as an expected count. It is 0 when `n` is 0.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.LOWER_LIMIT(5,0.9) = 2.43259102596
```

- **Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `central_interval`

- **In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:** type `=PHYSSTATS.CENTRAL_INTERVAL(n, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one row of cells, spilled from left to right: mu_min, mu_max. Leave the cells to the right empty. A pair `[low, high]` of expected counts.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CENTRAL_INTERVAL(5,0.9) = 1.97014956806 | 10.5130349087
```

- **Method:** It puts half of the missing probability in each tail.

### `onoff_p_bi`

- **In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:** type `=PHYSSTATS.ONOFF_P_BI(n_on, n_off, tau)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | number, from one cell or typed in | events (count) | the events counted in the on region | A whole number, 0 to 1,000,000 |
| `n_off` | number, from one cell or typed in | events (count) | the events counted in the off region | A whole number, 0 to 1,000,000 |
| `tau` | number, from one cell or typed in | none | the ratio of the off exposure to the on exposure | A finite number above 0 |

- **Result:** one number in one cell. The p-value, from 0 to 1. It is 1 when `n_on` is 0.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Hover over the cell to read the input name and the reason, then correct that input.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.ONOFF_P_BI(10,5,2) = 0.00850427144033
```

- **Method:** It sums the binomial tail of `n_on` out of `n_on + n_off` events, with the chance `1 / (1 + tau)`.

### `onoff_z_bi`

- **In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:** type `=PHYSSTATS.ONOFF_Z_BI(n_on, n_off, tau)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_on` | number, from one cell or typed in | events (count) | the events counted in the on region | A whole number, 1 to 1,000,000 |
| `n_off` | number, from one cell or typed in | events (count) | the events counted in the off region | A whole number, 0 to 1,000,000 |
| `tau` | number, from one cell or typed in | none | the ratio of the off exposure to the on exposure | A finite number above 0 |

- **Result:** one number in one cell. The significance in standard deviations. It is negative when the count is below the background.
- **Errors:** it fails when an input is outside its allowed range, or when `n_on` is 0 and there is no value (cell `#NUM!`). Hover over the cell to read the input name and the reason.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.ONOFF_Z_BI(10,5,2) = 2.38652301174
```

- **Method:** It turns the p-value of `onoff_p_bi` into a normal significance, from the smaller tail.

### `fc_gauss_acceptance`

- **In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:** type `=PHYSSTATS.FC_GAUSS_ACCEPTANCE(m, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number, from one cell or typed in | standard deviations | the true mean | A finite number, 0 or more |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one row of cells, spilled from left to right: lower, upper. Leave the cells to the right empty.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Hover over the cell to read the input name and the reason.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FC_GAUSS_ACCEPTANCE(1,0.9) = -0.731250808841 | 2.56923599808
```

- **Method:** It takes the values with the highest likelihood ratio until the range holds `cl` of the probability.

### `fc_gauss_interval`

- **In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:** type `=PHYSSTATS.FC_GAUSS_INTERVAL(x, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, from one cell or typed in | standard deviations | the measured value | Any finite number |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one row of cells, spilled from left to right: lower, upper. Leave the cells to the right empty.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Hover over the cell to read the input name and the reason.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FC_GAUSS_INTERVAL(1,0.9) = 0 | 2.64485362695
```

- **Method:** It finds the means whose acceptance range holds `x`.

### `fc_gauss_interval_sigma`

- **In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:** type `=PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA(x, sigma, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, from one cell or typed in | unit of the measurement | the measured value | Any finite number |
| `sigma` | number, from one cell or typed in | unit of the measurement | the standard deviation of the measurement | A finite number above 0 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one row of cells, spilled from left to right: lower, upper. Leave the cells to the right empty.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Hover over the cell to read the input name and the reason.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA(2,2,0.9) = 0 | 5.2897072539
```

- **Method:** It scales `x` by `sigma`, runs `fc_gauss_interval` and scales the result back.

**Asimov significance**

### `asimov_discovery_z`

- **In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:** type `=PHYSSTATS.ASIMOV_DISCOVERY_Z(s, b)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number, from one cell or typed in | none | the expected signal count | A finite number, 0 or more |
| `b` | number, from one cell or typed in | none | the expected background count | A finite number above 0 |

- **Result:** one number in one cell. The expected discovery significance, in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or `s / b` is not finite. Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100) = 0.983991644757
```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `asimov_discovery_z_unc`

- **In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:** type `=PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC(s, b, sigmaB)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number, from one cell or typed in | none | the expected signal count | A finite number, 0 or more |
| `b` | number, from one cell or typed in | none | the expected background count | A finite number above 0 |
| `sigmaB` | number, from one cell or typed in | none | the uncertainty of the background count | A finite number, 0 or more |

- **Result:** one number in one cell. The expected discovery significance, in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC(10,100,10) = 0.690196063297
```

- **Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `asimov_exclusion_z`

- **In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:** type `=PHYSSTATS.ASIMOV_EXCLUSION_Z(s, b)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number, from one cell or typed in | none | the expected signal count | A finite number, 0 or more |
| `b` | number, from one cell or typed in | none | the expected background count | A finite number above 0 |

- **Result:** one number in one cell. The expected exclusion significance, in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or `s / b` is not finite. Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.ASIMOV_EXCLUSION_Z(10,100) = 0.968485435686
```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

**Observed count significance**

### `discovery_p_value`

- **In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:** type `=PHYSSTATS.DISCOVERY_P_VALUE(n, b)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 1 to 1,000,000 |
| `b` | number, from one cell or typed in | none | the expected background count | A finite number above 0, up to 10,000,000 |

- **Result:** one row of cells, spilled from left to right: p, z. Leave the cells to the right empty. A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the p-value is too small for the type or is not below 1 (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.DISCOVERY_P_VALUE(10,3.2) = 0.00176188786818 | 2.91791749451
```

- **Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `lr_discovery_z`

- **In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:** type `=PHYSSTATS.LR_DISCOVERY_Z(n, b)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `b` | number, from one cell or typed in | none | the expected background count | A finite number above 0, up to 10,000,000 |

- **Result:** one number in one cell. The significance in standard deviations. It is negative when `n` is below `b`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.LR_DISCOVERY_Z(10,3.2) = 3.03128449073
```

- **Method:** It uses the signed square root of the likelihood ratio test statistic.

### `discovery_count`

- **In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:** type `=PHYSSTATS.DISCOVERY_COUNT(b, z)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | number, from one cell or typed in | none | the expected background count | A finite number above 0, up to 10,000,000 |
| `z` | number, from one cell or typed in | standard deviations | the significance you want, in standard deviations | A finite number above 0 |

- **Result:** one number in one cell. The smallest whole count that reaches the significance.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the count would pass 1,000,000 (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.DISCOVERY_COUNT(3.2,5) = 17.0000000000
```

- **Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

**CLs method and expected bands**

### `cls_values`

- **In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:** type `=PHYSSTATS.CLS_VALUES(n, s, b)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `s` | number, from one cell or typed in | none | the expected signal count | A finite number, 0 or more |
| `b` | number, from one cell or typed in | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |

- **Result:** one row of cells, spilled from left to right: cls_sb, cls_b, cls. Leave the cells to the right empty. Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or `CLb` is too small for the type (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CLS_VALUES(5,3,2) = 0.615960654833 | 0.983436391519 | 0.626335022931
```

- **Method:** It takes Poisson lower-tail sums and divides them.

### `cls_upper_limit`

- **In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:** type `=PHYSSTATS.CLS_UPPER_LIMIT(n, b, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `b` | number, from one cell or typed in | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one number in one cell. The upper limit of the signal, as an expected count.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the search for the root fails (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CLS_UPPER_LIMIT(5,2,0.95) = 8.54172183032
```

- **Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `cls_expected_limits`

- **In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:** type `=PHYSSTATS.CLS_EXPECTED_LIMITS(b, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | number, from one cell or typed in | none | the expected background count | A finite number above 0, up to 10,000,000 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one row of cells, spilled from left to right: minus_2, minus_1, median, plus_1, plus_2. Leave the cells to the right empty. Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or a quantile count passes 1,000,000 or the root search fails (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CLS_EXPECTED_LIMITS(3,0.95) = 2.99573227355 | 3.64326244622 | 5.39544954164 | 7.66305931497 | 10.1708927337
```

- **Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

**Feldman-Cousins Poisson intervals**

### `fc_acceptance`

- **In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:** type `=PHYSSTATS.FC_ACCEPTANCE(mu, b, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | number, from one cell or typed in | none (expected count) | the signal mean you test | A finite number from 0 to 10,000,000 |
| `b` | number, from one cell or typed in | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |

- **Result:** one row of cells, spilled from left to right: n_min, n_max. Leave the cells to the right empty. A pair `[low, high]` of whole counts. Counts between them are accepted.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). The sum `mu + b` must also be at most 10,000,000. Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FC_ACCEPTANCE(2,3,0.9) = 2.00000000000 | 9.00000000000
```

- **Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `fc_interval`

- **In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:** type `=PHYSSTATS.FC_INTERVAL(n, b, cl, step, muMax)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number, from one cell or typed in | events (count) | the number of events you counted | A whole number, 0 to 1,000,000 |
| `b` | number, from one cell or typed in | none (expected count) | the expected background count | A finite number from 0 to 10,000,000 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |
| `step` | number, from one cell or typed in | none | the spacing of the signal values to try | A finite number above 0 |
| `muMax` | number, from one cell or typed in | none | the largest signal value to try | A finite number, 0 or more. `mu_max / step` must be at most 1,000,000 |

- **Result:** one row of cells, spilled from left to right: mu_min, mu_max. Leave the cells to the right empty. A pair `[low, high]` of signal values on the grid.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FC_INTERVAL(5,3,0.9,0.05,15) = 0.00000000000 | 6.95000000000
```

- **Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

**Asymptotic profile likelihood**

### `p_value_from_q`

- **In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:** type `=PHYSSTATS.P_VALUE_FROM_Q(q)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number, from one cell or typed in | none | the test statistic | A finite number, 0 or more |

- **Result:** one row of cells, spilled from left to right: p, z. Leave the cells to the right empty. A pair `[p, z]`: the p-value and the significance in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.P_VALUE_FROM_Q(9) = 0.00134989803163 | 3.00000000000
```

- **Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `p_value_q_tilde`

- **In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:** type `=PHYSSTATS.P_VALUE_Q_TILDE(q, muOverSigma)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number, from one cell or typed in | none | the test statistic | A finite number, 0 or more |
| `muOverSigma` | number, from one cell or typed in | none | the tested signal divided by its spread | A finite number above 0 |

- **Result:** one row of cells, spilled from left to right: p, z. Leave the cells to the right empty. A pair `[p, z]`: the p-value and the significance in standard deviations.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.P_VALUE_Q_TILDE(9,1.5) = 0.0000884172852008 | 3.75000000000
```

- **Method:** It uses the asymptotic formula with a boundary at zero signal.

### `cls_from_q`

- **In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:** type `=PHYSSTATS.CLS_FROM_Q(q, qAsimov)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number, from one cell or typed in | none | the test statistic of the data | A finite number, 0 or more |
| `qAsimov` | number, from one cell or typed in | none | the test statistic of the Asimov data | A finite number, 0 or more |

- **Result:** one number in one cell. CLs, a number from 0 to 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CLS_FROM_Q(4,9) = 0.0270402020747
```

- **Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `expected_cls_limit`

- **In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:** type `=PHYSSTATS.EXPECTED_CLS_LIMIT(sigma, cl, nSigma)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | number, from one cell or typed in | none | the spread of the signal estimate | A finite number above 0 |
| `cl` | number, from one cell or typed in | none | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1 |
| `nSigma` | number, from one cell or typed in | standard deviations | the band, in standard deviations from the median (0 is the median) | A finite number |

- **Result:** one number in one cell. The expected limit, in the unit of `sigma`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the p-value is outside the normal range (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.EXPECTED_CLS_LIMIT(1,0.95,0) = 1.95996398454
```

- **Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

**On/off profile likelihood**

### `li_ma_z`

- **In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:** type `=PHYSSTATS.LI_MA_Z(nOn, nOff, alpha)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nOn` | number, from one cell or typed in | events (count) | the count in the signal region | A whole number, 0 to 1,000,000 |
| `nOff` | number, from one cell or typed in | events (count) | the count in the control region | A whole number, 0 to 1,000,000 |
| `alpha` | number, from one cell or typed in | none | the ratio of the exposure of the signal region to that of the control region | A finite number above 0 |

- **Result:** one number in one cell. The significance in standard deviations. It is 0 when both counts are 0.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.LI_MA_Z(60,100,0.5) = 1.10736626789
```

- **Method:** It uses the signed square root of the likelihood ratio (the method of Li and Ma).

### `onoff_profile_b`

- **In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:** type `=PHYSSTATS.ONOFF_PROFILE_B(nOn, nOff, tau, s)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nOn` | number, from one cell or typed in | events (count) | the count in the signal region | A whole number, 0 to 1,000,000 |
| `nOff` | number, from one cell or typed in | events (count) | the count in the control region | A whole number, 0 to 1,000,000 |
| `tau` | number, from one cell or typed in | none | the ratio of the control exposure to the signal exposure | A finite number above 0 |
| `s` | number, from one cell or typed in | none | the fixed signal count | A finite number, 0 or more |

- **Result:** one number in one cell. The fitted background in the signal region, as an expected count.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the result is not finite (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.ONOFF_PROFILE_B(60,100,2,10) = 50.0000000000
```

- **Method:** It solves a quadratic equation in closed form.

### `onoff_q`

- **In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:** type `=PHYSSTATS.ONOFF_Q(nOn, nOff, tau, s)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nOn` | number, from one cell or typed in | events (count) | the count in the signal region | A whole number, 0 to 1,000,000 |
| `nOff` | number, from one cell or typed in | events (count) | the count in the control region | A whole number, 0 to 1,000,000 |
| `tau` | number, from one cell or typed in | none | the ratio of the control exposure to the signal exposure | A finite number above 0 |
| `s` | number, from one cell or typed in | none | the signal count to test | A finite number, 0 or more |

- **Result:** one number in one cell. The test statistic `q`, 0 or more.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the result is not finite (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.ONOFF_Q(60,100,2,10) = 0.00000000000
```

- **Method:** It compares the likelihood at the fitted background with the best fit.

**Look-elsewhere corrections**

### `gross_vitells_p_global`

- **In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:** type `=PHYSSTATS.GROSS_VITELLS_P_GLOBAL(q, nRef, qRef)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number, from one cell or typed in | none | the test statistic of the peak | A finite number, 0 or more |
| `nRef` | number, from one cell or typed in | none | the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more | any value, as the meaning says |
| `qRef` | number, from one cell or typed in | none | the reference level | A finite number, 0 or more |

- **Result:** one number in one cell. The global p-value bound. It is not cut at 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the result is not finite (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.GROSS_VITELLS_P_GLOBAL(9,2,1) = 0.0379811758091
```

- **Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `trials_factor`

- **In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:** type `=PHYSSTATS.TRIALS_FACTOR(q, nRef, qRef)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number, from one cell or typed in | none | the test statistic of the peak | A finite number, 0 or more |
| `nRef` | number, from one cell or typed in | none | the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more | any value, as the meaning says |
| `qRef` | number, from one cell or typed in | none | the reference level | A finite number, 0 or more |

- **Result:** one number in one cell. The ratio of the global p-value to the local p-value.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the local p-value is too small for the type (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.TRIALS_FACTOR(9,2,1) = 28.1363294998
```

- **Method:** It divides `gross_vitells_p_global` by the local p-value.

### `sidak_p_global`

- **In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:** type `=PHYSSTATS.SIDAK_P_GLOBAL(pLocal, trials)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pLocal` | number, from one cell or typed in | none | the local p-value | A finite number from 0 to 1 |
| `trials` | number, from one cell or typed in | none | the number of independent trials | A finite number, 1 or more |

- **Result:** one number in one cell. The global p-value, from 0 to 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.SIDAK_P_GLOBAL(0.01,5) = 0.0490099501000
```

- **Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### Limits of all functions

| Excel name (id) | Arguments, units and ranges | Rust function |
|---|---|---|
| `PHYSSTATS.ASIMOV_DISCOVERY_Z` | s ≥ 0, b > 0 (events) | `asimov_discovery_z` |
| `PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC` | s ≥ 0, b > 0, sigmaB ≥ 0 (events; sigmaB is absolute uncertainty) | `asimov_discovery_z_unc` |
| `PHYSSTATS.ASIMOV_EXCLUSION_Z` | s ≥ 0, b > 0 (events) | `asimov_exclusion_z` |
| `PHYSSTATS.NORMAL_SF` | z in standard deviations, ±infinity allowed; no NaN | `normal_sf` |
| `PHYSSTATS.NORMAL_CDF` | z in standard deviations, ±infinity allowed; no NaN | `normal_cdf` |
| `PHYSSTATS.Z_FROM_P` | p in (0, 1) (upper-tail probability) | `z_from_p` |
| `PHYSSTATS.P_VALUE_FROM_Q` | q ≥ 0 (dimensionless) | `p_value_from_q` |
| `PHYSSTATS.P_VALUE_Q_TILDE` | q ≥ 0, muOverSigma > 0 (dimensionless) | `p_value_q_tilde` |
| `PHYSSTATS.CLS_FROM_Q` | q ≥ 0, qAsimov ≥ 0 (dimensionless) | `cls_from_q` |
| `PHYSSTATS.EXPECTED_CLS_LIMIT` | sigma > 0 (signal-strength units), cl in (0, 1), nSigma finite (standard deviations) | `expected_cls_limit` |
| `PHYSSTATS.GROSS_VITELLS_P_GLOBAL` | q ≥ 0, nRef ≥ 0 (mean upcrossings), qRef ≥ 0 (dimensionless levels) | `gross_vitells_p_global` |
| `PHYSSTATS.TRIALS_FACTOR` | q ≥ 0, nRef ≥ 0 (mean upcrossings), qRef ≥ 0 (dimensionless levels) | `trials_factor` |
| `PHYSSTATS.SIDAK_P_GLOBAL` | pLocal in [0, 1], trials ≥ 1 (dimensionless; trials may be noninteger) | `sidak_p_global` |
| `PHYSSTATS.LI_MA_Z` | nOn, nOff (event counts); alpha > 0 (on/off exposure ratio) | `li_ma_z` |
| `PHYSSTATS.ONOFF_PROFILE_B` | nOn, nOff (event counts); tau > 0 (off/on exposure ratio); s ≥ 0 (events) | `onoff_profile_b` |
| `PHYSSTATS.ONOFF_Q` | nOn, nOff (event counts); tau > 0 (off/on exposure ratio); s ≥ 0 (events) | `onoff_q` |
| `PHYSSTATS.POISSON_PMF` | n (event count), mu in [0, 10,000,000] (events) | `poisson_pmf` |
| `PHYSSTATS.POISSON_CDF` | n (event count), mu in [0, 10,000,000] (events) | `poisson_cdf` |
| `PHYSSTATS.POISSON_SF` | n (event count), mu in [0, 10,000,000] (events) | `poisson_sf` |
| `PHYSSTATS.CLS_VALUES` | n (event count); s, b ≥ 0, s + b ≤ 10,000,000 (events) | `cls_values` |
| `PHYSSTATS.CLS_UPPER_LIMIT` | n (event count), b in [0, 10,000,000] (events), cl in (0, 1) | `cls_upper_limit` |
| `PHYSSTATS.CLS_EXPECTED_LIMITS` | b in (0, 10,000,000] (events), cl in (0, 1) | `cls_expected_limits` |
| `PHYSSTATS.DISCOVERY_P_VALUE` | n in [1, 1,000,000] (event count), b in (0, 10,000,000] (events) | `discovery_p_value` |
| `PHYSSTATS.LR_DISCOVERY_Z` | n (event count), b in (0, 10,000,000] (events) | `lr_discovery_z` |
| `PHYSSTATS.DISCOVERY_COUNT` | b in (0, 10,000,000] (events), z > 0 (standard deviations) | `discovery_count` |
| `PHYSSTATS.FC_ACCEPTANCE` | mu, b ≥ 0, mu + b ≤ 10,000,000 (events); cl in (0, 1) | `fc_acceptance` |
| `PHYSSTATS.FC_INTERVAL` | n (event count), b in [0, 10,000,000], cl in (0, 1), step > 0, muMax ≥ 0 (means and step in events); muMax / step ≤ 1,000,000 | `fc_interval` |
| `PHYSSTATS.UPPER_LIMIT` | n (event count), cl in (0, 1) | `upper_limit` |
| `PHYSSTATS.LOWER_LIMIT` | n (event count), cl in (0, 1) | `lower_limit` |
| `PHYSSTATS.CENTRAL_INTERVAL` | n (event count), cl in (0, 1) | `central_interval` |
| `PHYSSTATS.BETA_CDF` | x in [0, 1], a > 0, b > 0 | `beta_cdf` |
| `PHYSSTATS.BETA_QUANTILE` | p in [0, 1], a > 0, b > 0 | `beta_quantile` |
| `PHYSSTATS.FRACTION_INTERVAL_BAYES` | k, n (counts, k ≤ n), cl in (0, 1), priorA > 0, priorB > 0 | `fraction_interval_bayes` |
| `PHYSSTATS.FRACTION_MEDIAN_BAYES` | k, n (counts, k ≤ n), priorA > 0, priorB > 0 | `fraction_median_bayes` |
| `PHYSSTATS.FRACTION_INTERVAL_EXACT` | k, n (counts, k ≤ n), cl in (0, 1) | `fraction_interval_exact` |
| `PHYSSTATS.FRACTION_INTERVAL_WILSON` | k, n (counts, k ≤ n), cl in (0, 1) | `fraction_interval_wilson` |
| `PHYSSTATS.CASH` | counts (range of whole numbers), model (range of the same size, each ≥ 0) | `cash` |
| `PHYSSTATS.CSTAT` | counts (range of whole numbers), model (range of the same size, each ≥ 0) | `cstat` |
| `PHYSSTATS.CSTAT_EXPECTED` | model (range, each in (0, 900,000]) | `cstat_expected` |
| `PHYSSTATS.WSTAT` | tau > 0, onCounts, offCounts (ranges of whole numbers), modelSignal (range, each ≥ 0), all of the same size | `wstat` |
| `PHYSSTATS.COUNT_RATIO_INTERVAL` | a, b (counts, a + b ≥ 1), exposureA, exposureB > 0, cl in (0, 1), method (0 exact, 1 Wilson, 2 Bayes), priorA, priorB > 0 | `count_ratio_interval` |
| `PHYSSTATS.HARDNESS_RATIO_INTERVAL` | hard, soft (counts, hard + soft ≥ 1), exposureHard, exposureSoft > 0, cl in (0, 1), method, priorA, priorB > 0 | `hardness_ratio_interval` |
| `PHYSSTATS.ONOFF_P_BI` | n_on, n_off (event counts), tau > 0 | `onoff_p_bi` |
| `PHYSSTATS.ONOFF_Z_BI` | n_on ≥ 1, n_off (event counts), tau > 0 | `onoff_z_bi` |
| `PHYSSTATS.FC_GAUSS_ACCEPTANCE` | m ≥ 0 (standard deviations), cl in (0, 1) | `fc_gauss_acceptance` |
| `PHYSSTATS.FC_GAUSS_INTERVAL` | x (standard deviations), cl in (0, 1) | `fc_gauss_interval` |
| `PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA` | x, sigma > 0 (same unit), cl in (0, 1) | `fc_gauss_interval_sigma` |

The C functions `count_ratio_interval` and `hardness_ratio_interval` return two limits and an absent-limit status. The add-in does not offer them: a cell holds one number.

`POISSON_SF(n, mu)` returns **P(N ≥ n)**, including n. `POISSON_CDF` returns
P(N ≤ n), and `POISSON_PMF` returns P(N = n).

Scalar functions return one cell. These functions spill one row, from left to right:

| Function id | Columns (units) |
|---|---|
| `P_VALUE_FROM_Q`, `P_VALUE_Q_TILDE`, `DISCOVERY_P_VALUE` | p (probability), z (standard deviations) |
| `CLS_VALUES` | cls_sb, cls_b, cls (dimensionless) |
| `CLS_EXPECTED_LIMITS` | minus_2, minus_1, median, plus_1, plus_2 (signal events) |
| `FC_ACCEPTANCE` | n_min, n_max (event counts) |
| `FC_INTERVAL`, `CENTRAL_INTERVAL` | mu_min, mu_max (events) |
| `FRACTION_INTERVAL_BAYES`, `FRACTION_INTERVAL_EXACT`, `FRACTION_INTERVAL_WILSON` | low, high (fractions from 0 to 1) |
| `FC_GAUSS_ACCEPTANCE`, `FC_GAUSS_INTERVAL`, `FC_GAUSS_INTERVAL_SIGMA` | lower, upper (unit of the measurement) |
| `COUNT_RATIO_INTERVAL` | low, high (rate ratio); high is the cell error `#N/A` when the upper limit does not exist |
| `HARDNESS_RATIO_INTERVAL` | low, high (from -1 to 1); high is 1 when the rate ratio has no upper limit |

`UPPER_LIMIT`, `LOWER_LIMIT` and the CLs limits return events;
`EXPECTED_CLS_LIMIT` returns the same units as sigma. `ONOFF_PROFILE_B` returns
background events, `ONOFF_Q` returns a dimensionless statistic, and
`DISCOVERY_COUNT` returns an event count. Feldman-Cousins intervals use the caller's
grid, so step controls their resolution. See the [function guide](guide/index.md)
for the mathematical definitions and numerical limits.

**Beta, fractions and Cash statistics**

### `beta_cdf`

- **In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

- **Call:** type `=PHYSSTATS.BETA_CDF(x, a, b)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, from one cell or typed in | none | a number from 0 to 1 | See the meaning |
| `a` | number, from one cell or typed in | none | the first shape, finite, above 0, at most 2,000,000 | See the meaning |
| `b` | number, from one cell or typed in | none | the second shape, finite, above 0, at most 2,000,000 | See the meaning |

- **Result:** one number in one cell. The regularized incomplete beta function, a number from 0 to 1. No unit.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the series does not converge (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.BETA_CDF(0.3,1,1) = 0.300000000000
```

- **Method:** It sums a continued fraction and uses the mirror form `1 - I(1-x; b, a)` for large `x`.

### `beta_quantile`

- **In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

- **Call:** type `=PHYSSTATS.BETA_QUANTILE(p, a, b)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number, from one cell or typed in | none | a probability, above 0 and below 1 | See the meaning |
| `a` | number, from one cell or typed in | none | the first shape, above 0, at most 2,000,000 | See the meaning |
| `b` | number, from one cell or typed in | none | the second shape, above 0, at most 2,000,000 | See the meaning |

- **Result:** one number in one cell. The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the result is below the smallest normal number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.BETA_QUANTILE(0.5,3,1) = 0.793700525984
```

- **Method:** It halves the range 0 to 1 until no float lies between the ends.

### `fraction_interval_bayes`

- **In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

- **Call:** type `=PHYSSTATS.FRACTION_INTERVAL_BAYES(k, n, cl, priorA, priorB)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number, from one cell or typed in | none | the number of successes | A whole number, 0 to `n` |
| `n` | number, from one cell or typed in | none | the number of trials | A whole number, 1 to 1,000,000 |
| `cl` | number, from one cell or typed in | none | the central confidence level, above 0 and below 1 | There is no default |
| `priorA` | number, from one cell or typed in | none | the prior shapes, above 0, at most 1,000,000 | 1 and 1 is the uniform prior; 0.5 and 0.5 is the Jeffreys prior |
| `priorB` | number, from one cell or typed in | none | the prior shapes, above 0, at most 1,000,000 | 1 and 1 is the uniform prior; 0.5 and 0.5 is the Jeffreys prior |

- **Result:** one row of cells, spilled from left to right: low, high. Leave the cells to the right empty. `[low, high]`, two numbers from 0 to 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or a quantile has no value (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FRACTION_INTERVAL_BAYES(3,10,0.9,1,1) = 0.135075472920 | 0.564374188289
```

- **Method:** It takes the quantiles at `alpha/2` and `1 - alpha/2` of the Beta(k + prior_a, n - k + prior_b) posterior, with `alpha = 1 - cl`.

### `fraction_median_bayes`

- **In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

- **Call:** type `=PHYSSTATS.FRACTION_MEDIAN_BAYES(k, n, priorA, priorB)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number, from one cell or typed in | none | the number of successes | A whole number, 0 to `n` |
| `n` | number, from one cell or typed in | none | the number of trials | A whole number, 1 to 1,000,000 |
| `priorA` | number, from one cell or typed in | none | the prior shapes, above 0, at most 1,000,000 | There is no default |
| `priorB` | number, from one cell or typed in | none | the prior shapes, above 0, at most 1,000,000 | There is no default |

- **Result:** one number in one cell. The median, a number from 0 to 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or the quantile has no value (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FRACTION_MEDIAN_BAYES(3,10,1,1) = 0.323804462585
```

- **Method:** It is the quantile at 1/2 of the posterior of [fraction_interval_bayes](#fraction_interval_bayes).

### `fraction_interval_exact`

- **In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

- **Call:** type `=PHYSSTATS.FRACTION_INTERVAL_EXACT(k, n, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number, from one cell or typed in | none | the number of successes | A whole number, 0 to `n` |
| `n` | number, from one cell or typed in | none | the number of trials | A whole number, 1 to 1,000,000 |
| `cl` | number, from one cell or typed in | none | the central confidence level, above 0 and below 1 | There is no default |

- **Result:** one row of cells, spilled from left to right: low, high. Leave the cells to the right empty. `[low, high]`, two numbers from 0 to 1. `low` is 0 for `k = 0` and `high` is 1 for `k = n`.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or a quantile has no value (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FRACTION_INTERVAL_EXACT(3,10,0.9) = 0.087264433914 | 0.606624216105
```

- **Method:** It uses the beta quantiles `beta_quantile(alpha/2, k, n-k+1)` and `beta_quantile(1 - alpha/2, k+1, n-k)`.

### `fraction_interval_wilson`

- **In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

- **Call:** type `=PHYSSTATS.FRACTION_INTERVAL_WILSON(k, n, cl)` in a cell. Replace each name with a number or a cell, for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number, from one cell or typed in | none | the number of successes | A whole number, 0 to `n` |
| `n` | number, from one cell or typed in | none | the number of trials | A whole number, 1 to 1,000,000 |
| `cl` | number, from one cell or typed in | none | the central confidence level, above 0 and below 1 | There is no default |

- **Result:** one row of cells, spilled from left to right: low, high. Leave the cells to the right empty. `[low, high]`, two numbers from 0 to 1.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.FRACTION_INTERVAL_WILSON(3,10,0.9) = 0.126876583903 | 0.558300204130
```

- **Method:** It solves `(k/n - p)^2 = z^2 p (1-p) / n` for `p`, with `z = z_from_p(alpha/2)`, and finds the second root without a subtraction.

### `cash`

- **In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

- **Call:** type `=PHYSSTATS.CASH(counts, model)` in a cell. Replace each name with a number or a cell (a range such as `A1:A4` for a list of bins), for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `counts` | range of cells, one column or one row | none | the observed counts per bin | A range of whole numbers, each 0 to 1,000,000, at least 1 bin |
| `model` | range of cells, one column or one row | none | the expected count per bin | A range of the same length, each 0 to 10,000,000 |

- **Result:** one number in one cell. `C = 2 sum (m - n ln m)`, no unit.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or a bin has `m = 0` with `n` above 0 (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed, or ranges of different sizes.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CASH(A1:A4,B1:B4) = -38.449156016330
```

- **Method:** It sums the Poisson log-likelihood terms that depend on the model.

### `cstat`

- **In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

- **Call:** type `=PHYSSTATS.CSTAT(counts, model)` in a cell. Replace each name with a number or a cell (a range such as `A1:A4` for a list of bins), for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `counts` | range of cells, one column or one row | none | the observed counts per bin | A range of whole numbers, each 0 to 1,000,000, at least 1 bin |
| `model` | range of cells, one column or one row | none | the expected count per bin | A range of the same length, each 0 to 10,000,000 |

- **Result:** one number in one cell. A number, 0 or more.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or a bin has `m = 0` with `n` above 0 (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed, or ranges of different sizes.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CSTAT(A1:A4,B1:B4) = 3.874656434932
```

- **Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.

### `cstat_expected`

- **In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

- **Call:** type `=PHYSSTATS.CSTAT_EXPECTED(model)` in a cell. Replace each name with a number or a cell (a range such as `A1:A4` for a list of bins), for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | range of cells, one column or one row | none | the expected counts | A range, at least 1, each above 0 and at most 900,000. The values are taken as known, not fitted |

- **Result:** one row of cells, spilled from left to right: mean, variance. Leave the cells to the right empty. `[mean, variance]`, two numbers.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed, or ranges of different sizes.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.CSTAT_EXPECTED(B1:B4) = 4.328921399157 | 8.319288852964
```

- **Method:** It sums the exact Poisson terms for counts within 12 standard deviations of each mean, plus 40.

### `wstat`

- **In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

- **Call:** type `=PHYSSTATS.WSTAT(tau, onCounts, offCounts, modelSignal)` in a cell. Replace each name with a number or a cell (a range such as `A1:A4` for a list of bins), for example `A1`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | number, from one cell or typed in | none | the control exposure divided by the signal exposure | Finite, above 0 |
| `onCounts` | range of cells, one column or one row | none | the counts in the signal region | A range, each 0 to 1,000,000, at least 1 |
| `offCounts` | range of cells, one column or one row | none | the counts in the control region | Same length |
| `modelSignal` | range of cells, one column or one row | none | the expected signal per bin | Same length, each 0 or more |

- **Result:** one number in one cell. A number, 0 or more.
- **Errors:** it fails when an input is outside its allowed range or is not a finite number (cell `#NUM!`), or a bin gives no value (cell `#NUM!`). Cell `#NUM!` means an input is out of range: hover over the cell to read the input name and the reason, then correct that input. Cell `#VALUE!` means a wrong argument, for example a fraction where a whole number is needed, or ranges of different sizes.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.WSTAT(2,A1:A4,B1:B4,C1:C4) = 10.027434707123
```

- **Method:** It sums [onoff_q](#onoff_q) over the bins; each background is at its best value.

### `count_ratio_interval`

- **In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

- **Call:** type `=PHYSSTATS.COUNT_RATIO_INTERVAL(a, b, exposureA, exposureB, cl, method, priorA, priorB)` in a cell. Use `method` 0 for exact, 1 for Wilson and 2 for Bayes; the prior cells count only for method 2, but give a value in each.
- **Inputs:** `a` and `b` are whole counts with `a + b` from 1 to 1,000,000. `exposureA` and `exposureB` are finite and above 0. `cl` is above 0 and below 1. `priorA` and `priorB` are above 0 and at most 1,000,000.
- **Result:** one row of two cells: low and high. When the upper limit does not exist (`b` is 0 with method 0 or 1), the high cell is the error `#N/A`, not a number.
- **Errors:** cell `#NUM!` means an input is out of range; hover over the cell to read the input name. Cell `#VALUE!` means a wrong argument.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.COUNT_RATIO_INTERVAL(5,2,1,1,0.9,0,0.5,0.5) = 0.518052919451985, 17.7351873273322
```

- **Method:** It takes the limits of the fraction `a / (a + b)` and maps them to the ratio of the rates.

### `hardness_ratio_interval`

- **In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

- **Call:** type `=PHYSSTATS.HARDNESS_RATIO_INTERVAL(hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB)` in a cell. The method and the priors are as for `COUNT_RATIO_INTERVAL`.
- **Result:** one row of two cells: low and high, from -1 to 1. When the rate ratio has no upper limit, high is 1.
- **Errors:** as for `COUNT_RATIO_INTERVAL`.
- **Example:** type this formula in a cell:

```text
=PHYSSTATS.HARDNESS_RATIO_INTERVAL(5,2,1,1,0.9,0,0.5,0.5) = -0.317477127689328, 0.893248999059526
```

- **Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`.

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| Core `invalid_input` | `#NUM!` | Core input name and reason, for example `b: must be above 0` |
| Core `no_value` | `#NUM!` | Core field (possibly empty), a colon, and the numerical reason |
| Other `PhysStatsError`, including malformed integer transport arguments | `#VALUE!` | Wrapper error message |

Hover over an error cell to read the message supplied by `CustomFunctions.Error`.
The engine type also reserves `#N/A`; no current core error maps to it. Unexpected
JavaScript exceptions pass through, and initialization failures are reported to
the runtime console. A missing engine or a failed wasm fetch is not a mapped
numerical error.

An input that is not a number, such as text, gives `#VALUE!` before the function runs. The [XLL page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel-xll.md) says how the XLL reports errors: it gives the same cell codes, without the hover text.

## Number types

- Every function uses double precision (`f64`). Excel has no single-precision call.
- A count must be a whole number from 0 to 1,000,000. A fraction in a count gives `#VALUE!` or `#NUM!`.
- `NORMAL_SF` and `NORMAL_CDF` accept plus or minus infinity. All other inputs must be finite.
- A function with a spilled result writes several cells to the right. Leave them empty.

## Accuracy

A validation report covers all 30 functions in double and single precision. It holds 532 test rows for double precision.
Each test row compares the result with a slow, exact calculation (mpmath, at 60 digits). Where scipy and numpy have the same function, it also compares with them in double precision.
Each row has a bound: `|result - reference| <= k * eps * scale`. Here `eps` is the size of one rounding step of the number type, and `scale` and `k` are set for each row.
The report lists the largest error of each function. For double precision, the largest value in the report is 3,095,000,000, for `onoff_q`, in the units of the report.
These values are measured errors. They are not a promise for all inputs. See the [validation report](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/validation-report.json).

The batch functions `onoff_profile_b_batch` and `batch_kernel` are in the Rust library only.
Not in this language: onoff_profile_b_batch, batch_kernel, count_ratio_interval, hardness_ratio_interval

## Uncertainty

This section is for a reader who wants a standard deviation for each input. Every formula above keeps its name, its arguments and its result. Existing formulas do not change.

The same name cannot work for both, because a cell holds one number. So each function that has an uncertain form has a second name with `_U` at the end. The arguments are the inputs in the same order, then one standard deviation for each input in the same order.

Plain formula and uncertain formula side by side:

```text
=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100) = 0.983991644757
=PHYSSTATS.ASIMOV_DISCOVERY_Z_U(10,100,1,10) = 0.983991644757 | 0.107951818250 |
```

The result of a `_U` formula is a row of three cells: value, std_dev, note. The value has the same bits as the plain result. The std_dev has the unit of its input. A function with more than one output gives one row for each output, for example `=PHYSSTATS.P_VALUE_FROM_Q_U(9,0.5)` gives two rows (p, then z). Leave the cells to the right and below empty.

- An empty standard deviation cell counts as 0 (an exact input). If all inputs are exact, std_dev is 0.
- A count (a whole number such as `n`) is exact. Its standard deviation cell must be empty or 0, else the cell shows `#NUM!`.
- The note cell is empty, or has the text `near_limit: <input>` when the nominal value plus or minus 2 standard deviations leaves the range of that input. The result is complete; this is a warning, not a failure.
- An output that is not available has `#N/A` in the first two cells and the reason in the note cell. The other outputs are normal.
- A standard deviation that is negative, infinite or not a number gives `#NUM!` with the text `std_dev` in the hover message.

These are the 28 functions that have a `_U` form. `DISCOVERY_COUNT` and `FC_ACCEPTANCE` have whole-number results and have no `_U` form. Every function that Excel has today and that is in scope has a `_U` form; no in-scope function is missing from this add-in.

| Uncertain formula | Plain formula |
|---|---|
| `PHYSSTATS.ASIMOV_DISCOVERY_Z_U` | `PHYSSTATS.ASIMOV_DISCOVERY_Z` |
| `PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC_U` | `PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC` |
| `PHYSSTATS.ASIMOV_EXCLUSION_Z_U` | `PHYSSTATS.ASIMOV_EXCLUSION_Z` |
| `PHYSSTATS.NORMAL_SF_U` | `PHYSSTATS.NORMAL_SF` |
| `PHYSSTATS.NORMAL_CDF_U` | `PHYSSTATS.NORMAL_CDF` |
| `PHYSSTATS.Z_FROM_P_U` | `PHYSSTATS.Z_FROM_P` |
| `PHYSSTATS.P_VALUE_FROM_Q_U` | `PHYSSTATS.P_VALUE_FROM_Q` |
| `PHYSSTATS.P_VALUE_Q_TILDE_U` | `PHYSSTATS.P_VALUE_Q_TILDE` |
| `PHYSSTATS.CLS_FROM_Q_U` | `PHYSSTATS.CLS_FROM_Q` |
| `PHYSSTATS.EXPECTED_CLS_LIMIT_U` | `PHYSSTATS.EXPECTED_CLS_LIMIT` |
| `PHYSSTATS.GROSS_VITELLS_P_GLOBAL_U` | `PHYSSTATS.GROSS_VITELLS_P_GLOBAL` |
| `PHYSSTATS.TRIALS_FACTOR_U` | `PHYSSTATS.TRIALS_FACTOR` |
| `PHYSSTATS.SIDAK_P_GLOBAL_U` | `PHYSSTATS.SIDAK_P_GLOBAL` |
| `PHYSSTATS.LI_MA_Z_U` | `PHYSSTATS.LI_MA_Z` |
| `PHYSSTATS.ONOFF_PROFILE_B_U` | `PHYSSTATS.ONOFF_PROFILE_B` |
| `PHYSSTATS.ONOFF_Q_U` | `PHYSSTATS.ONOFF_Q` |
| `PHYSSTATS.POISSON_PMF_U` | `PHYSSTATS.POISSON_PMF` |
| `PHYSSTATS.POISSON_CDF_U` | `PHYSSTATS.POISSON_CDF` |
| `PHYSSTATS.POISSON_SF_U` | `PHYSSTATS.POISSON_SF` |
| `PHYSSTATS.CLS_VALUES_U` | `PHYSSTATS.CLS_VALUES` |
| `PHYSSTATS.CLS_UPPER_LIMIT_U` | `PHYSSTATS.CLS_UPPER_LIMIT` |
| `PHYSSTATS.CLS_EXPECTED_LIMITS_U` | `PHYSSTATS.CLS_EXPECTED_LIMITS` |
| `PHYSSTATS.DISCOVERY_P_VALUE_U` | `PHYSSTATS.DISCOVERY_P_VALUE` |
| `PHYSSTATS.LR_DISCOVERY_Z_U` | `PHYSSTATS.LR_DISCOVERY_Z` |
| `PHYSSTATS.FC_INTERVAL_U` | `PHYSSTATS.FC_INTERVAL` |
| `PHYSSTATS.UPPER_LIMIT_U` | `PHYSSTATS.UPPER_LIMIT` |
| `PHYSSTATS.LOWER_LIMIT_U` | `PHYSSTATS.LOWER_LIMIT` |
| `PHYSSTATS.CENTRAL_INTERVAL_U` | `PHYSSTATS.CENTRAL_INTERVAL` |

## More on numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

Newest first. This is what an Excel user can see. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

- Unreleased: if the registry does not have this version, build the Excel add-in and the Excel XLL from a checkout. They have all 30 functions in double precision.
- Unreleased: the C library under the XLL has 60 numerical entry points and three utilities. [Build them from a checkout](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md).
- Unreleased: a plain-language page for the library and for each function: [functions page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/functions.md).

## Functions that are not available yet

The two batch functions `onoff_profile_b_batch` and `batch_kernel` take arrays of Rust data and are in the Rust library only. All other functions are in the add-in. A range of cells is passed to the Cash functions as one list of bins, so these functions work on a column or a row.

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

## Technical notes

These notes are for people who work on the add-in. The private `excel/` add-in exposes 35 numerical functions through Office.js custom functions. Nothing is published to AppSource or npm. The native Excel XLL chain follows this Office.js chain; it is a separate binding. The [XLL page](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel-xll.md) holds the XLL install and technical text.

The offline gate runs the repository's
local manifest checker; it does not contact that online validator or sideload
Excel. Publishing and deployment remain owner operations.

### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`, waits for Office readiness, fetches the wasm module, calls
`setEngine`, installs the Excel error factory and associates every function id.
The manifest supplies namespace `PHYSSTATS` and links the page, script and metadata.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the JSDoc in `excel/src/functions.ts`; `functions-json --check` checks it without
writing. The metadata provides function and parameter descriptions for Excel.
The TypeScript functions call the private JavaScript wrapper's `f64` members;
all statistics run in the Rust wasm module, using the core crate's libm math.
Structured wrapper results become one-row arrays. There is no JavaScript
reimplementation of the statistics and no runtime npm dependency.

### Lint and tests

Install the host tools outside the checkout (owner setup):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate adds that prefix's `node_modules/.bin` to PATH; `RICEMATH_JS_TOOLS`
can select another prefix. Run `nice -n 10 tools/gate.sh` from the checkout.
Its Excel steps are:

- Check generated `functions.json` against JSDoc.
- Run strict TypeScript checks with no emit, including tests when Node types exist.
- Run typescript-eslint strict checks on source and tests, check exception syntax,
  and run Prettier on every file under `excel/`.
- Check the manifest locally, including namespace, version, HTTPS URLs and resources.
- Run every `excel/tests/*.test.ts` under Node with type stripping and the built
  wasm module. No Excel host is needed. Tests replay native f64 fixture results,
  check dispatch and errors, metadata, runtime registrations and the build.
- Build the add-in into `target/excel/dist`.

An ESLint exception must use `// eslint-disable-next-line <rule> -- <reason>`.
The TypeScript is erasable; no runtime package installation occurs in the gate.
`docs.test.ts` also runs the example, checks the output line by line against this
guide, verifies the source block and every function id, and proves that an edited
output line fails with its document line number. Each new test runs under one minute.

### Example source

The complete checked source:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const text =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(" | "),
            )
            .join("; ");
    console.log(`${formula} = ${text}`);
  } catch (error) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!/.test(error.message)) throw error;
    console.log(`${formula} = ${error.message}`);
  }
}

cell("=PHYSSTATS.NORMAL_SF(3)", (): number => functions.normalSf(3));
cell("=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100)", (): number => functions.asimovDiscoveryZ(10, 100));
cell("=PHYSSTATS.POISSON_PMF(10,3.2)", (): number => functions.poissonPmf(10, 3.2));
cell("=PHYSSTATS.DISCOVERY_P_VALUE(10,3.2)", (): number[][] => functions.discoveryPValue(10, 3.2));
cell("=PHYSSTATS.SIDAK_P_GLOBAL(0.01,5)", (): number => functions.sidakPGlobal(0.01, 5));
cell("=PHYSSTATS.ASIMOV_DISCOVERY_Z(1,0)", (): number => functions.asimovDiscoveryZ(1, 0));
cell("=PHYSSTATS.POISSON_PMF(1.5,3.2)", (): number => functions.poissonPmf(1.5, 3.2));
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

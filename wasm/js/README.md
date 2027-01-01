# @ricemath/phys-stats, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

The package `@ricemath/phys-stats` gives you the 41 functions of the library as a WebAssembly module (a small program that runs in Node and in browsers). It has a thin JavaScript wrapper and TypeScript types. The wrapper computes nothing: every number comes from the module.

## Install

```sh
npm install @ricemath/phys-stats
```

- **Versions:** Node 22 or later, or a current browser with WebAssembly. The package is an ES module (it uses `import`). It has no dependencies.
- **Platforms:** any system where Node 22 or a browser runs. The module is the same on every system.
- **Release:** version 0.1.1 on npm, published 2026-12-10.
- **Import line:**

```js
import { load, PhysStatsError } from '@ricemath/phys-stats';
```

TypeScript finds the types (`phys-stats.d.ts`) by itself. You need no `@types` package.

## Quick start

### Node: get a result

With no argument, `load()` reads the `phys-stats.wasm` file of the package.

```js
import { load } from '@ricemath/phys-stats';

const stats = await load();
console.log(stats.f64.normalSf(3));
// 0.001349898031630093
console.log(stats.f64.asimovDiscoveryZ(10, 100));
// 0.9839916447569407
console.log(stats.f64.poissonPmf(10, 3.2));
// 0.0012647200634353668
```

### Node: show an error

```js
import { load, PhysStatsError } from '@ricemath/phys-stats';

const stats = await load();
try {
  stats.f64.asimovDiscoveryZ(10, 0);
} catch (error) {
  if (error instanceof PhysStatsError) console.log(error.code, error.input);
  // invalid_input b
}
```

### Browser

With no argument, `load()` fetches `phys-stats.wasm` from the folder of `phys-stats.js`.
A bundler can move the `.wasm` file. In that case, fetch the file yourself and pass the bytes.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/phys-stats';

const bytes = await (await fetch(new URL('./phys-stats.wasm', location.href))).arrayBuffer();
const stats = await load(bytes);
console.log(stats.f64.normalCdf(1.3));
```

## Functions

`load()` returns an object `stats` with `version`, `exports`, `functionNames`, `f64` and `f32`.
Use `stats.f64` for double precision. Use `stats.f32` for single precision: it rounds the inputs to single precision, computes in single precision and widens the results to JavaScript numbers.
Both objects have the same members. The example of each function below shows both calls.
Both objects also have `call(name, args)`. It takes the C name of a function and returns the raw list of results.

| Function | What it does |
|---|---|
| [`asimovDiscoveryZ`](#asimovdiscoveryz) | Tells you how strong a signal of size `s` over a background `b` will look on average. |
| [`asimovDiscoveryZUnc`](#asimovdiscoveryzunc) | Does the same as `asimov_discovery_z`, and also counts the doubt about the background. |
| [`asimovExclusionZ`](#asimovexclusionz) | Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. |
| [`clsFromQ`](#clsfromq) | Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. |
| [`expectedClsLimit`](#expectedclslimit) | Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. |
| [`pValueFromQ`](#pvaluefromq) | Turns a test statistic `q` into a p-value and a significance. |
| [`pValueQTilde`](#pvalueqtilde) | Does the same for the one-sided limit statistic, which cannot go below zero signal. |
| [`clsExpectedLimits`](#clsexpectedlimits) | Tells you the limits that you expect to get when only the background is present. |
| [`clsUpperLimit`](#clsupperlimit) | Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. |
| [`clsValues`](#clsvalues) | Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. |
| [`discoveryCount`](#discoverycount) | Tells you the smallest count that would be a discovery at significance `z` over a background `b`. |
| [`discoveryPValue`](#discoverypvalue) | Tells you how likely it is that the background alone gives `n` events or more. |
| [`lrDiscoveryZ`](#lrdiscoveryz) | Tells you the significance of `n` events over a background `b` by the likelihood ratio. |
| [`fcAcceptance`](#fcacceptance) | Tells you which counts the method accepts when the true signal is `mu`. |
| [`fcInterval`](#fcinterval) | Gives you the range of signal values that fit your count `n` over a background `b`. |
| [`grossVitellsPGlobal`](#grossvitellspglobal) | Tells you the chance that a peak this high shows up anywhere in your search range. |
| [`sidakPGlobal`](#sidakpglobal) | Tells you the chance that at least one of several independent trials gives a p-value this small. |
| [`trialsFactor`](#trialsfactor) | Tells you how many times larger the global p-value is than the local one. |
| [`centralInterval`](#centralinterval) | Gives you a low and a high value for the average that fit a count of `n` events. |
| [`onoffPBi`](#onoffpbi) | Gives you the chance of a count this high or higher in an on/off measurement, by the binomial method. |
| [`onoffZBi`](#onoffzbi) | Gives you the significance, in standard deviations, of an on/off measurement, by the binomial method. |
| [`fcGaussAcceptance`](#fcgaussacceptance) | Gives you the Feldman-Cousins acceptance range of a Gaussian measurement for a true mean `m`. |
| [`fcGaussInterval`](#fcgaussinterval) | Gives you the Feldman-Cousins interval of the true mean for a Gaussian measurement `x` with a standard deviation of 1. |
| [`fcGaussIntervalSigma`](#fcgaussintervalsigma) | Gives you the same interval for a measurement `x` with a standard deviation `sigma`. |
| [`lowerLimit`](#lowerlimit) | Tells you the smallest average that still fits a count of `n` events at your confidence level. |
| [`upperLimit`](#upperlimit) | Tells you the largest average that still fits a count of `n` events at your confidence level. |
| [`normalCdf`](#normalcdf) | Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. |
| [`normalSf`](#normalsf) | Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. |
| [`zFromP`](#zfromp) | Tells you how many standard deviations a p-value is worth. |
| [`liMaZ`](#limaz) | Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. |
| [`onoffProfileB`](#onoffprofileb) | Tells you the best fit for the background when the signal is fixed to `s`. |
| [`onoffQ`](#onoffq) | Gives you the test statistic for a signal `s` in an on/off search. |
| [`poissonCdf`](#poissoncdf) | Tells you how likely it is to count `n` events or fewer when you expect `mu`. |
| [`poissonPmf`](#poissonpmf) | Tells you how likely it is to count exactly `n` events when you expect `mu`. |
| [`poissonSf`](#poissonsf) | Tells you how likely it is to count `n` events or more when you expect `mu`. |
| [`betaCdf`](#betacdf) | Tells you the share of a beta curve that lies at or below `x`. |
| [`betaQuantile`](#betaquantile) | Tells you the `x` at which a beta curve has collected the share `p`. |
| [`fractionIntervalBayes`](#fractionintervalbayes) | Gives you a credible range for a fraction `k / n` with a beta prior. |
| [`fractionMedianBayes`](#fractionmedianbayes) | Gives you the middle value of the Bayesian result for a fraction `k / n`. |
| [`fractionIntervalExact`](#fractionintervalexact) | Gives you the exact (Clopper-Pearson) range for a fraction `k / n`. |
| [`fractionIntervalWilson`](#fractionintervalwilson) | Gives you the Wilson score range for a fraction `k / n`. |
| [`cash`](#cash) | Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts. |
| [`cstat`](#cstat) | Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit. |
| [`cstatExpected`](#cstatexpected) | Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit. |
| [`wstat`](#wstat) | Gives you the W statistic for on/off counts with a free background. You need it when the background has no model. |
| [`countRatioInterval`](#countratiointerval) | Gives you limits for the ratio of the rates of two counts. You need it for small counts. |
| [`hardnessRatioInterval`](#hardnessratiointerval) | Gives you limits for the hardness ratio of a hard and a soft count. You need it for the colour of a source with few counts. |

### `asimovDiscoveryZ`

- **In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:** `stats.f64.asimovDiscoveryZ(s, b)` or `stats.f32.asimovDiscoveryZ(s, b)`. Type: `asimovDiscoveryZ(s: number, b: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number above 0. |
- **Result:** `number`. The expected discovery significance, in standard deviations.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or `s / b` is not finite.
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.asimovDiscoveryZ(20, 100));
  console.log(stats.f32.asimovDiscoveryZ(20, 100));
  ```

  ```text
  1.938343011582086
  1.9383431673049927
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `asimovDiscoveryZUnc`

- **In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:** `stats.f64.asimovDiscoveryZUnc(s, b, sigmaB)` or `stats.f32.asimovDiscoveryZUnc(s, b, sigmaB)`. Type: `asimovDiscoveryZUnc(s: number, b: number, sigmaB: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number above 0. |
  | `sigmaB` | `number` | events (expected count) | The uncertainty of the background count. | A finite number, 0 or more. |
- **Result:** `number`. The expected discovery significance, in standard deviations.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.asimovDiscoveryZUnc(20, 100, 10));
  console.log(stats.f32.asimovDiscoveryZUnc(20, 100, 10));
  ```

  ```text
  1.3493311367659802
  1.3493311405181885
  ```

- **Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `asimovExclusionZ`

- **In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:** `stats.f64.asimovExclusionZ(s, b)` or `stats.f32.asimovExclusionZ(s, b)`. Type: `asimovExclusionZ(s: number, b: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number above 0. |
- **Result:** `number`. The expected exclusion significance, in standard deviations.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or `s / b` is not finite.
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.asimovExclusionZ(20, 100));
  console.log(stats.f32.asimovExclusionZ(20, 100));
  ```

  ```text
  1.880342692492269
  1.8803426027297974
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `clsFromQ`

- **In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:** `stats.f64.clsFromQ(q, qAsimov)` or `stats.f32.clsFromQ(q, qAsimov)`. Type: `clsFromQ(q: number, qAsimov: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | The test statistic of the data. | A finite number, 0 or more. |
  | `qAsimov` | `number` | none | The test statistic of the Asimov data. | A finite number, 0 or more. |
- **Result:** `number`. CLs, a number from 0 to 1.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.clsFromQ(2, 9));
  console.log(stats.f32.clsFromQ(2, 9));
  ```

  ```text
  0.08335003556507664
  0.0833500474691391
  ```

- **Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `expectedClsLimit`

- **In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:** `stats.f64.expectedClsLimit(sigma, cl, nSigma)` or `stats.f32.expectedClsLimit(sigma, cl, nSigma)`. Type: `expectedClsLimit(sigma: number, cl: number, nSigma: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | `number` | none | The spread of the signal estimate. | A finite number above 0. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `nSigma` | `number` | standard deviations | The band, in standard deviations from the median (0 is the median). | A finite number. |
- **Result:** `number`. The expected limit, in the unit of `sigma`.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the p-value is outside the normal range (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
- **Example:**

  ```js
  console.log(stats.f64.expectedClsLimit(1, 0.95, 0));
  console.log(stats.f32.expectedClsLimit(1, 0.95, 0));
  ```

  ```text
  1.9599639845400536
  1.9599637985229492
  ```

- **Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### `pValueFromQ`

- **In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:** `stats.f64.pValueFromQ(q)` or `stats.f32.pValueFromQ(q)`. Type: `pValueFromQ(q: number): PValue`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | The test statistic. | A finite number, 0 or more. |
- **Result:** `PValue`, a frozen object with these fields. A pair `[p, z]`: the p-value and the significance in standard deviations.
  - `p` (`number`): the p-value, from 0 to 1.
  - `z` (`number`): the significance, in standard deviations.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.pValueFromQ(9));
  console.log(stats.f32.pValueFromQ(9));
  ```

  ```text
  { p: 0.001349898031630093, z: 3 }
  { p: 0.0013498986372724175, z: 3 }
  ```

- **Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `pValueQTilde`

- **In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:** `stats.f64.pValueQTilde(q, muOverSigma)` or `stats.f32.pValueQTilde(q, muOverSigma)`. Type: `pValueQTilde(q: number, muOverSigma: number): PValue`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | The test statistic. | A finite number, 0 or more. |
  | `muOverSigma` | `number` | none | The tested signal divided by its spread. | A finite number above 0. |
- **Result:** `PValue`, a frozen object with these fields. A pair `[p, z]`: the p-value and the significance in standard deviations.
  - `p` (`number`): the p-value, from 0 to 1.
  - `z` (`number`): the significance, in standard deviations.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.pValueQTilde(9, 2));
  console.log(stats.f32.pValueQTilde(9, 2));
  ```

  ```text
  { p: 0.000577025042390766, z: 3.25 }
  { p: 0.0005770255229435861, z: 3.25 }
  ```

- **Method:** It uses the asymptotic formula with a boundary at zero signal.

### `clsExpectedLimits`

- **In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:** `stats.f64.clsExpectedLimits(b, cl)` or `stats.f32.clsExpectedLimits(b, cl)`. Type: `clsExpectedLimits(b: number, cl: number): ClsExpectedLimits`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `number` | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `ClsExpectedLimits`, a frozen object with these fields. Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.
  - `minus_2` (`number`): expected limit at -2 standard deviations.
  - `minus_1` (`number`): expected limit at -1 standard deviation.
  - `median` (`number`): expected limit at the median.
  - `plus_1` (`number`): expected limit at +1 standard deviation.
  - `plus_2` (`number`): expected limit at +2 standard deviations.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or a quantile count passes 1,000,000 or the root search fails (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
- **Example:**

  ```js
  console.log(stats.f64.clsExpectedLimits(4, 0.95));
  console.log(stats.f32.clsExpectedLimits(4, 0.95));
  ```

  ```text
  {
    minus_2: 3.529868280605743,
    minus_1: 4.184442961888396,
    median: 5.888105120814737,
    plus_1: 8.05393765910853,
    plus_2: 10.477499299316278
  }
  {
    minus_2: 3.5298678874969482,
    minus_1: 4.184442043304443,
    median: 5.8881049156188965,
    plus_1: 8.053937911987305,
    plus_2: 10.477499961853027
  }
  ```

- **Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### `clsUpperLimit`

- **In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:** `stats.f64.clsUpperLimit(n, b, cl)` or `stats.f32.clsUpperLimit(n, b, cl)`. Type: `clsUpperLimit(n: number, b: number, cl: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `number`. The upper limit of the signal, as an expected count.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the search for the root fails (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.clsUpperLimit(5, 4, 0.95));
  console.log(stats.f32.clsUpperLimit(5, 4, 0.95));
  ```

  ```text
  6.92411061075284
  6.924109935760498
  ```

- **Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `clsValues`

- **In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:** `stats.f64.clsValues(n, s, b)` or `stats.f32.clsValues(n, s, b)`. Type: `clsValues(n: number, s: number, b: number): ClsValues`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `s` | `number` | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  - Also: The sum `s + b` must also be at most 10,000,000.
- **Result:** `ClsValues`, a frozen object with these fields. Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.
  - `cls_sb` (`number`): CLs+b, a probability from 0 to 1.
  - `cls_b` (`number`): CLb, a probability from 0 to 1.
  - `cls` (`number`): CLs, the first divided by the second.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or `CLb` is too small for the type (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.clsValues(5, 3, 4));
  console.log(stats.f32.clsValues(5, 3, 4));
  ```

  ```text
  {
    cls_sb: 0.3007082761743608,
    cls_b: 0.785130387030405,
    cls: 0.3830042514488941
  }
  {
    cls_sb: 0.30070826411247253,
    cls_b: 0.7851303815841675,
    cls: 0.38300424814224243
  }
  ```

- **Method:** It takes Poisson lower-tail sums and divides them.

### `discoveryCount`

- **In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:** `stats.f64.discoveryCount(b, z)` or `stats.f32.discoveryCount(b, z)`. Type: `discoveryCount(b: number, z: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `number` | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
  | `z` | `number` | standard deviations | The significance you want, in standard deviations. | A finite number above 0. |
- **Result:** `number`. The smallest whole count that reaches the significance.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the count would pass 1,000,000 (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
- **Example:**

  ```js
  console.log(stats.f64.discoveryCount(4, 3));
  console.log(stats.f32.discoveryCount(4, 3));
  ```

  ```text
  12
  12
  ```

- **Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### `discoveryPValue`

- **In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:** `stats.f64.discoveryPValue(n, b)` or `stats.f32.discoveryPValue(n, b)`. Type: `discoveryPValue(n: number, b: number): PValue`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 1 to 1,000,000. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
- **Result:** `PValue`, a frozen object with these fields. A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.
  - `p` (`number`): the p-value, from 0 to 1.
  - `z` (`number`): the significance, in standard deviations.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the p-value is too small for the type or is not below 1 (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.discoveryPValue(12, 4));
  console.log(stats.f32.discoveryPValue(12, 4));
  ```

  ```text
  { p: 0.0009152291472700601, z: 3.1164449878842775 }
  { p: 0.000915228039957583, z: 3.116445302963257 }
  ```

- **Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `lrDiscoveryZ`

- **In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:** `stats.f64.lrDiscoveryZ(n, b)` or `stats.f32.lrDiscoveryZ(n, b)`. Type: `lrDiscoveryZ(n: number, b: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
- **Result:** `number`. The significance in standard deviations. It is negative when `n` is below `b`.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.lrDiscoveryZ(12, 4));
  console.log(stats.f32.lrDiscoveryZ(12, 4));
  ```

  ```text
  3.219735226386578
  3.2197353839874268
  ```

- **Method:** It uses the signed square root of the likelihood ratio test statistic.

### `fcAcceptance`

- **In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:** `stats.f64.fcAcceptance(mu, b, cl)` or `stats.f32.fcAcceptance(mu, b, cl)`. Type: `fcAcceptance(mu: number, b: number, cl: number): CountRange`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | `number` | events (expected count) | The signal mean you test. | A finite number from 0 to 10,000,000. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `CountRange`, a frozen object with these fields. A pair `[low, high]` of whole counts. Counts between them are accepted.
  - `n_min` (`number`): lowest accepted count.
  - `n_max` (`number`): highest accepted count.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`). The sum `mu + b` must also be at most 10,000,000.
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.fcAcceptance(2, 3, 0.9));
  console.log(stats.f32.fcAcceptance(2, 3, 0.9));
  ```

  ```text
  { n_min: 2, n_max: 9 }
  { n_min: 2, n_max: 9 }
  ```

- **Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `fcInterval`

- **In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:** `stats.f64.fcInterval(n, b, cl, step, muMax)` or `stats.f32.fcInterval(n, b, cl, step, muMax)`. Type: `fcInterval(n: number, b: number, cl: number, step: number, muMax: number): Interval`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `b` | `number` | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `step` | `number` | events (signal mean) | The spacing of the signal values to try. | A finite number above 0. |
  | `muMax` | `number` | events (signal mean) | The largest signal value to try. | A finite number, 0 or more. `mu_max / step` must be at most 1,000,000. |
- **Result:** `Interval`, a frozen object with these fields. A pair `[low, high]` of signal values on the grid.
  - `mu_min` (`number`): low end of the range, in expected events.
  - `mu_max` (`number`): high end of the range, in expected events.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.fcInterval(5, 3, 0.9, 0.05, 20));
  console.log(stats.f32.fcInterval(5, 3, 0.9, 0.05, 20));
  ```

  ```text
  { mu_min: 0, mu_max: 6.95 }
  { mu_min: 0, mu_max: 6.950000286102295 }
  ```

- **Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

### `grossVitellsPGlobal`

- **In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:** `stats.f64.grossVitellsPGlobal(q, nRef, qRef)` or `stats.f32.grossVitellsPGlobal(q, nRef, qRef)`. Type: `grossVitellsPGlobal(q: number, nRef: number, qRef: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | The test statistic of the peak. | A finite number, 0 or more. |
  | `nRef` | `number` | none | The expected number of up-crossings at the level `q_ref`. | A finite number, 0 or more. |
  | `qRef` | `number` | none | The reference level. | A finite number, 0 or more. |
- **Result:** `number`. The global p-value bound. It is not cut at 1.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the result is not finite (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
- **Example:**

  ```js
  console.log(stats.f64.grossVitellsPGlobal(16, 3, 1));
  console.log(stats.f32.grossVitellsPGlobal(16, 3, 1));
  ```

  ```text
  0.001690924352276621
  0.0016909244004637003
  ```

- **Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `sidakPGlobal`

- **In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:** `stats.f64.sidakPGlobal(pLocal, trials)` or `stats.f32.sidakPGlobal(pLocal, trials)`. Type: `sidakPGlobal(pLocal: number, trials: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pLocal` | `number` | none (probability) | The local p-value. | A finite number from 0 to 1. |
  | `trials` | `number` | none | The number of independent trials. | A finite number, 1 or more. |
- **Result:** `number`. The global p-value, from 0 to 1.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.sidakPGlobal(0.01, 5));
  console.log(stats.f32.sidakPGlobal(0.01, 5));
  ```

  ```text
  0.049009950100000005
  0.04900994896888733
  ```

- **Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### `trialsFactor`

- **In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:** `stats.f64.trialsFactor(q, nRef, qRef)` or `stats.f32.trialsFactor(q, nRef, qRef)`. Type: `trialsFactor(q: number, nRef: number, qRef: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | The test statistic of the peak. | A finite number, 0 or more. |
  | `nRef` | `number` | none | The expected number of up-crossings at the level `q_ref`. | A finite number, 0 or more. |
  | `qRef` | `number` | none | The reference level. | A finite number, 0 or more. |
- **Result:** `number`. The ratio of the global p-value to the local p-value.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the local p-value is too small for the type (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
- **Example:**

  ```js
  console.log(stats.f64.trialsFactor(16, 3, 1));
  console.log(stats.f32.trialsFactor(16, 3, 1));
  ```

  ```text
  53.38989740870703
  53.38988494873047
  ```

- **Method:** It divides `gross_vitells_p_global` by the local p-value.

### `centralInterval`

- **In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:** `stats.f64.centralInterval(n, cl)` or `stats.f32.centralInterval(n, cl)`. Type: `centralInterval(n: number, cl: number): Interval`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `Interval`, a frozen object with these fields. A pair `[low, high]` of expected counts.
  - `mu_min` (`number`): low end of the range, in expected events.
  - `mu_max` (`number`): high end of the range, in expected events.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.centralInterval(3, 0.9));
  console.log(stats.f32.centralInterval(3, 0.9));
  ```

  ```text
  { mu_min: 0.8176914471639536, mu_max: 7.753656527932727 }
  { mu_min: 0.8176915049552917, mu_max: 7.753656387329102 }
  ```

- **Method:** It puts half of the missing probability in each tail.

### `betaCdf`

- **In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

- **Call:** `stats.f64.betaCdf(x, a, b)` or `stats.f32.betaCdf(x, a, b)`. Type: `betaCdf(x: number, a: number, b: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | fraction | The point to look at. | A number from 0 to 1. |
  | `a` | `number` | none | The first shape. | A finite number above 0. |
  | `b` | `number` | none | The second shape. | A finite number above 0. |
- **Result:** `number`. The regularized incomplete beta function, from 0 to 1.

- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.betaCdf(0.5, 2, 3));
  console.log(stats.f32.betaCdf(0.5, 2, 3));
  ```

  ```text
  0.6875
  0.6875
  ```

### `betaQuantile`

- **In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

- **Call:** `stats.f64.betaQuantile(p, a, b)` or `stats.f32.betaQuantile(p, a, b)`. Type: `betaQuantile(p: number, a: number, b: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | fraction | The share. | A number from 0 to 1. |
  | `a` | `number` | none | The first shape. | A finite number above 0. |
  | `b` | `number` | none | The second shape. | A finite number above 0. |
- **Result:** `number`. The point `x`, from 0 to 1.

- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.betaQuantile(0.5, 2, 3));
  console.log(stats.f32.betaQuantile(0.5, 2, 3));
  ```

  ```text
  0.3857275681323894
  0.38572758436203003
  ```

### `fractionIntervalBayes`

- **In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

- **Call:** `stats.f64.fractionIntervalBayes(k, n, cl, priorA, priorB)` or `stats.f32.fractionIntervalBayes(k, n, cl, priorA, priorB)`. Type: `fractionIntervalBayes(k: number, n: number, cl: number, priorA: number, priorB: number): FractionInterval`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `number` (whole number) | count | The number of successes. | A whole number, 0 to `n`. |
  | `n` | `number` (whole number) | count | The number of trials. | A whole number, 1 or more. |
  | `cl` | `number` | fraction | The confidence level (0.95 means 95 percent). | A finite number above 0 and below 1. |
  | `priorA` | `number` | none | The first shape of the beta prior. | A finite number above 0. |
  | `priorB` | `number` | none | The second shape of the beta prior. | A finite number above 0. |
- **Result:** `FractionInterval`, a frozen object with these fields.

  - `low` (`number`): low end of the range, as a fraction.
  - `high` (`number`): high end of the range, as a fraction.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.fractionIntervalBayes(3, 10, 0.95, 1, 1));
  console.log(stats.f32.fractionIntervalBayes(3, 10, 0.95, 1, 1));
  ```

  ```text
  { low: 0.10926344381909814, high: 0.6097425595724211 }
  { low: 0.10926348716020584, high: 0.6097424626350403 }
  ```

### `fractionMedianBayes`

- **In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

- **Call:** `stats.f64.fractionMedianBayes(k, n, priorA, priorB)` or `stats.f32.fractionMedianBayes(k, n, priorA, priorB)`. Type: `fractionMedianBayes(k: number, n: number, priorA: number, priorB: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `number` (whole number) | count | The number of successes. | A whole number, 0 to `n`. |
  | `n` | `number` (whole number) | count | The number of trials. | A whole number, 1 or more. |
  | `priorA` | `number` | none | The first shape of the beta prior. | A finite number above 0. |
  | `priorB` | `number` | none | The second shape of the beta prior. | A finite number above 0. |
- **Result:** `number`. The median of the posterior, as a fraction.

- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.fractionMedianBayes(3, 10, 1, 1));
  console.log(stats.f32.fractionMedianBayes(3, 10, 1, 1));
  ```

  ```text
  0.3238044625851876
  0.323804646730423
  ```

### `fractionIntervalExact`

- **In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

- **Call:** `stats.f64.fractionIntervalExact(k, n, cl)` or `stats.f32.fractionIntervalExact(k, n, cl)`. Type: `fractionIntervalExact(k: number, n: number, cl: number): FractionInterval`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `number` (whole number) | count | The number of successes. | A whole number, 0 to `n`. |
  | `n` | `number` (whole number) | count | The number of trials. | A whole number, 1 or more. |
  | `cl` | `number` | fraction | The confidence level (0.95 means 95 percent). | A finite number above 0 and below 1. |
- **Result:** `FractionInterval`, a frozen object with these fields.

  - `low` (`number`): low end of the range, as a fraction.
  - `high` (`number`): high end of the range, as a fraction.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.fractionIntervalExact(3, 10, 0.95));
  console.log(stats.f32.fractionIntervalExact(3, 10, 0.95));
  ```

  ```text
  { low: 0.06673951117773452, high: 0.6524528500599971 }
  { low: 0.0667395293712616, high: 0.6524529457092285 }
  ```

### `fractionIntervalWilson`

- **In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

- **Call:** `stats.f64.fractionIntervalWilson(k, n, cl)` or `stats.f32.fractionIntervalWilson(k, n, cl)`. Type: `fractionIntervalWilson(k: number, n: number, cl: number): FractionInterval`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `number` (whole number) | count | The number of successes. | A whole number, 0 to `n`. |
  | `n` | `number` (whole number) | count | The number of trials. | A whole number, 1 or more. |
  | `cl` | `number` | fraction | The confidence level (0.95 means 95 percent). | A finite number above 0 and below 1. |
- **Result:** `FractionInterval`, a frozen object with these fields.

  - `low` (`number`): low end of the range, as a fraction.
  - `high` (`number`): high end of the range, as a fraction.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.fractionIntervalWilson(3, 10, 0.95));
  console.log(stats.f32.fractionIntervalWilson(3, 10, 0.95));
  ```

  ```text
  { low: 0.10779126740630104, high: 0.6032218525388546 }
  { low: 0.10779127478599548, high: 0.6032218337059021 }
  ```

### `cash`

- **In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

- **Call:** `stats.f64.cash(counts, model)` or `stats.f32.cash(counts, model)`. Type: `cash(counts: ArrayLike<number>, model: ArrayLike<number>): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `counts` | `ArrayLike<number>` | none | The observed counts per bin. | A list of whole numbers, each 0 to 1,000,000, at least 1 bin. |
  | `model` | `ArrayLike<number>` | none | The expected count per bin. | A list of the same length, each 0 to 10,000,000. |
- **Result:** `number`. `C = 2 sum (m - n ln m)`, no unit.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a list is not an array of numbers, the lists have different lengths, or a count is not an exact whole number. Pass lists of the same length and whole counts.
- **Example:**

  ```js
  console.log(stats.f64.cash([3, 0, 12, 5], [2.5, 1.25, 9, 6.5]));
  console.log(stats.f32.cash([3, 0, 12, 5], [2.5, 1.25, 9, 6.5]));
  ```

  ```text
  -38.44915601633011
  -38.44915771484375
  ```

- **Method:** It sums the Poisson log-likelihood terms that depend on the model.

### `cstat`

- **In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

- **Call:** `stats.f64.cstat(counts, model)` or `stats.f32.cstat(counts, model)`. Type: `cstat(counts: ArrayLike<number>, model: ArrayLike<number>): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `counts` | `ArrayLike<number>` | none | The observed counts per bin. | A list of whole numbers, each 0 to 1,000,000, at least 1 bin. |
  | `model` | `ArrayLike<number>` | none | The expected count per bin. | A list of the same length, each 0 to 10,000,000. |
- **Result:** `number`. A number, 0 or more.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a list is not an array of numbers, the lists have different lengths, or a count is not an exact whole number. Pass lists of the same length and whole counts.
- **Example:**

  ```js
  console.log(stats.f64.cstat([3, 0, 12, 5], [2.5, 1.25, 9, 6.5]));
  console.log(stats.f32.cstat([3, 0, 12, 5], [2.5, 1.25, 9, 6.5]));
  ```

  ```text
  3.8746564349315595
  3.8746562004089355
  ```

- **Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.

### `cstatExpected`

- **In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

- **Call:** `stats.f64.cstatExpected(model)` or `stats.f32.cstatExpected(model)`. Type: `cstatExpected(model: ArrayLike<number>): CstatExpected`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | `ArrayLike<number>` | none | The expected counts. | A list, at least 1, each above 0 and at most 900,000. The values are taken as known, not fitted. |
- **Result:** `CstatExpected`, a frozen object with these fields.

  - `mean` (`number`): the mean of the C-statistic.
  - `variance` (`number`): the variance of the C-statistic.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a list is not an array of numbers, the lists have different lengths, or a count is not an exact whole number. Pass lists of the same length and whole counts.
- **Example:**

  ```js
  console.log(stats.f64.cstatExpected([2.5, 1.25, 9, 6.5]));
  console.log(stats.f32.cstatExpected([2.5, 1.25, 9, 6.5]));
  ```

  ```text
  { mean: 4.328921399157203, variance: 8.319288852963574 }
  { mean: 4.328920364379883, variance: 8.31928825378418 }
  ```

- **Method:** It sums the exact Poisson terms for counts within 12 standard deviations of each mean, plus 40.

### `wstat`

- **In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

- **Call:** `stats.f64.wstat(tau, onCounts, offCounts, modelSignal)` or `stats.f32.wstat(tau, onCounts, offCounts, modelSignal)`. Type: `wstat(tau: number, onCounts: ArrayLike<number>, offCounts: ArrayLike<number>, modelSignal: ArrayLike<number>): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau` | `number` | none | The control exposure divided by the signal exposure. | Finite, above 0. |
  | `onCounts` | `ArrayLike<number>` | none | The counts in the signal region. | A list, each 0 to 1,000,000, at least 1. |
  | `offCounts` | `ArrayLike<number>` | none | The counts in the control region. | Same length. |
  | `modelSignal` | `ArrayLike<number>` | none | The expected signal per bin. | Same length, each 0 or more. |
- **Result:** `number`. A number, 0 or more.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a list is not an array of numbers, the lists have different lengths, or a count is not an exact whole number. Pass lists of the same length and whole counts.
- **Example:**

  ```js
  console.log(stats.f64.wstat(2, [10, 3, 0, 7], [20, 4, 5, 0], [3, 1, 0, 2.5]));
  console.log(stats.f32.wstat(2, [10, 3, 0, 7], [20, 4, 5, 0], [3, 1, 0, 2.5]));
  ```

  ```text
  10.02743470712251
  10.027435302734375
  ```

- **Method:** It sums onoff_q over the bins; each background is at its best value.

### `countRatioInterval`

- **In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

- **Call:** `stats.f64.countRatioInterval(a, b, exposureA, exposureB, cl, method)` or `stats.f32.countRatioInterval(a, b, exposureA, exposureB, cl, method)`. Type: `countRatioInterval(a: number, b: number, exposureA: number, exposureB: number, cl: number, method: RatioMethod): RatioInterval`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` (whole number) | count | The first count. | A whole number; `a + b` is 1 to 1,000,000. |
  | `b` | `number` (whole number) | count | The second count. | A whole number, 0 or more. |
  | `exposureA` | `number` | any one unit | The exposure of the first count. | A finite number above 0. |
  | `exposureB` | `number` | same unit | The exposure of the second count. | A finite number above 0. |
  | `cl` | `number` | fraction | The central confidence level. | A finite number above 0 and below 1. |
  | `method` | `RatioMethod` | none | `'exact'`, `'wilson'` or `{ kind: 'bayes', priorA, priorB }`. | The two priors are above 0 and at most 1,000,000. |
- **Result:** `RatioInterval`, a frozen object with these fields.

  - `low` (`number`): low end of the ratio of `(a / exposureA)` to `(b / exposureB)`.
  - `high` (`number` or `null`): high end. It is `null` when the upper limit does not exist (`b` is 0 with `'exact'` or `'wilson'`); it is never a plain number then.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number, the method is not one of the three forms, or the argument count is wrong.
- **Example:**

  ```js
  console.log(stats.f64.countRatioInterval(5, 2, 1, 1, 0.9, 'exact'));
  console.log(stats.f32.countRatioInterval(5, 2, 1, 1, 0.9, 'exact'));
  console.log(stats.f64.countRatioInterval(5, 0, 1, 1, 0.9, 'exact'));
  console.log(stats.f32.countRatioInterval(5, 0, 1, 1, 0.9, 'exact'));
  ```

  ```text
  { low: 0.5180529194519855, high: 17.735187327332124 }
  { low: 0.5180530548095703, high: 17.735193252563477 }
  { low: 1.218673683682758, high: null }
  { low: 1.2186737060546875, high: null }
  ```

- **Method:** It takes the limits of the fraction `a / (a + b)` and maps them to the ratio of the rates. The background is not subtracted.

### `hardnessRatioInterval`

- **In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

- **Call:** `stats.f64.hardnessRatioInterval(hard, soft, exposureHard, exposureSoft, cl, method)` or `stats.f32.hardnessRatioInterval(hard, soft, exposureHard, exposureSoft, cl, method)`. Type: `hardnessRatioInterval(hard: number, soft: number, exposureHard: number, exposureSoft: number, cl: number, method: RatioMethod): HardnessInterval`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hard` | `number` (whole number) | count | The hard count. | A whole number; `hard + soft` is 1 to 1,000,000. |
  | `soft` | `number` (whole number) | count | The soft count. | A whole number, 0 or more. |
  | `exposureHard` | `number` | any one unit | The exposure of the hard band. | A finite number above 0. |
  | `exposureSoft` | `number` | same unit | The exposure of the soft band. | A finite number above 0. |
  | `cl` | `number` | fraction | The central confidence level. | A finite number above 0 and below 1. |
  | `method` | `RatioMethod` | none | As for `countRatioInterval`. | As for `countRatioInterval`. |
- **Result:** `HardnessInterval`, a frozen object with these fields.

  - `low` (`number`): low end, from -1 to 1.
  - `high` (`number`): high end, from -1 to 1. It is 1 when the rate ratio has no upper limit.
- **Errors:** as for `countRatioInterval`.
- **Example:**

  ```js
  console.log(stats.f64.hardnessRatioInterval(5, 2, 1, 1, 0.9, 'exact'));
  console.log(stats.f32.hardnessRatioInterval(5, 2, 1, 1, 0.9, 'exact'));
  ```

  ```text
  { low: -0.31747712768932757, high: 0.8932489990595254 }
  { low: -0.3174770176410675, high: 0.8932490348815918 }
  ```

- **Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`.

### `lowerLimit`

- **In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:** `stats.f64.lowerLimit(n, cl)` or `stats.f32.lowerLimit(n, cl)`. Type: `lowerLimit(n: number, cl: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `number`. The lower limit of the mean, as an expected count. It is 0 when `n` is 0.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.lowerLimit(3, 0.9));
  console.log(stats.f32.lowerLimit(3, 0.9));
  ```

  ```text
  1.1020653282493211
  1.1020655632019043
  ```

- **Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `upperLimit`

- **In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:** `stats.f64.upperLimit(n, cl)` or `stats.f32.upperLimit(n, cl)`. Type: `upperLimit(n: number, cl: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `cl` | `number` | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `number`. The upper limit of the mean, as an expected count.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.upperLimit(3, 0.9));
  console.log(stats.f32.upperLimit(3, 0.9));
  ```

  ```text
  6.680783068255863
  6.680782794952393
  ```

- **Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `normalCdf`

- **In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:** `stats.f64.normalCdf(z)` or `stats.f32.normalCdf(z)`. Type: `normalCdf(z: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `number` | standard deviations | The distance from the middle, in standard deviations. | Any number that is not NaN. |
- **Result:** `number`. The lower-tail probability, from 0 to 1.
- **Errors:** the call throws `PhysStatsError`. `z` is NaN (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.normalCdf(1.3));
  console.log(stats.f32.normalCdf(1.3));
  ```

  ```text
  0.9031995154143897
  0.9031994938850403
  ```

- **Method:** It uses the error function.

### `normalSf`

- **In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- **Call:** `stats.f64.normalSf(z)` or `stats.f32.normalSf(z)`. Type: `normalSf(z: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `number` | standard deviations | The distance from the middle, in standard deviations. | Any number that is not NaN (not a number). |
- **Result:** `number`. The upper-tail probability, from 0 to 1.
- **Errors:** the call throws `PhysStatsError`. `z` is NaN (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.normalSf(3));
  console.log(stats.f32.normalSf(3));
  ```

  ```text
  0.001349898031630093
  0.0013498986372724175
  ```

- **Method:** It uses the complementary error function, so small tails stay exact.

### `zFromP`

- **In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:** `stats.f64.zFromP(p)` or `stats.f32.zFromP(p)`. Type: `zFromP(p: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | none (probability) | The p-value (a probability). | At least the smallest normal number of the type, and below 1. |
- **Result:** `number`. The significance `z`, in standard deviations.
- **Errors:** the call throws `PhysStatsError`. `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
- **Example:**

  ```js
  console.log(stats.f64.zFromP(0.00135));
  console.log(stats.f32.zFromP(0.00135));
  ```

  ```text
  2.9999769927033926
  2.9999771118164062
  ```

- **Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### `liMaZ`

- **In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:** `stats.f64.liMaZ(nOn, nOff, alpha)` or `stats.f32.liMaZ(nOn, nOff, alpha)`. Type: `liMaZ(nOn: number, nOff: number, alpha: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `number` (whole number) | events | The count in the signal region. | A whole number, 0 to 1,000,000. |
  | `nOff` | `number` (whole number) | events | The count in the control region. | A whole number, 0 to 1,000,000. |
  | `alpha` | `number` | none | The ratio of the exposure of the signal region to that of the control region. | A finite number above 0. |
- **Result:** `number`. The significance in standard deviations. It is 0 when both counts are 0.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.liMaZ(30, 50, 0.5));
  console.log(stats.f32.liMaZ(30, 50, 0.5));
  ```

  ```text
  0.7830261972794333
  0.7830262184143066
  ```

- **Method:** It uses the signed square root of the likelihood ratio.

### `onoffProfileB`

- **In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:** `stats.f64.onoffProfileB(nOn, nOff, tau, s)` or `stats.f32.onoffProfileB(nOn, nOff, tau, s)`. Type: `onoffProfileB(nOn: number, nOff: number, tau: number, s: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `number` (whole number) | events | The count in the signal region. | A whole number, 0 to 1,000,000. |
  | `nOff` | `number` (whole number) | events | The count in the control region. | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | The ratio of the control exposure to the signal exposure. | A finite number above 0. |
  | `s` | `number` | events (expected count) | The fixed signal count. | A finite number, 0 or more. |
- **Result:** `number`. The fitted background in the signal region, as an expected count.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the result is not finite (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.onoffProfileB(30, 50, 2, 5));
  console.log(stats.f32.onoffProfileB(30, 50, 2, 5));
  ```

  ```text
  25
  25
  ```

- **Method:** It solves a quadratic equation in closed form.

### `onoffQ`

- **In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:** `stats.f64.onoffQ(nOn, nOff, tau, s)` or `stats.f32.onoffQ(nOn, nOff, tau, s)`. Type: `onoffQ(nOn: number, nOff: number, tau: number, s: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `number` (whole number) | events | The count in the signal region. | A whole number, 0 to 1,000,000. |
  | `nOff` | `number` (whole number) | events | The count in the control region. | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | The ratio of the control exposure to the signal exposure. | A finite number above 0. |
  | `s` | `number` | events (expected count) | The signal count to test. | A finite number, 0 or more. |
- **Result:** `number`. The test statistic `q`, 0 or more.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the result is not finite (`no_value`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `no_value`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.onoffQ(30, 50, 2, 5));
  console.log(stats.f32.onoffQ(30, 50, 2, 5));
  ```

  ```text
  0
  0
  ```

- **Method:** It compares the likelihood at the fitted background with the best fit.

### `poissonCdf`

- **In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `stats.f64.poissonCdf(n, mu)` or `stats.f32.poissonCdf(n, mu)`. Type: `poissonCdf(n: number, mu: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `mu` | `number` | events (expected count) | The expected number of events. | A finite number from 0 to 10,000,000. |
- **Result:** `number`. The probability of `n` events or fewer, from 0 to 1.
- **Errors:** the call throws `PhysStatsError`. `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.poissonCdf(10, 3.2));
  console.log(stats.f32.poissonCdf(10, 3.2));
  ```

  ```text
  0.9995028321952507
  0.9995028376579285
  ```

- **Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `poissonPmf`

- **In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `stats.f64.poissonPmf(n, mu)` or `stats.f32.poissonPmf(n, mu)`. Type: `poissonPmf(n: number, mu: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `mu` | `number` | events (expected count) | The expected number of events. | A finite number from 0 to 10,000,000. |
- **Result:** `number`. The probability of exactly `n` events, from 0 to 1.
- **Errors:** the call throws `PhysStatsError`. `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.poissonPmf(10, 3.2));
  console.log(stats.f32.poissonPmf(10, 3.2));
  ```

  ```text
  0.0012647200634353668
  0.0012647185940295458
  ```

- **Method:** It works in logarithms, so large counts do not overflow.

### `poissonSf`

- **In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `stats.f64.poissonSf(n, mu)` or `stats.f32.poissonSf(n, mu)`. Type: `poissonSf(n: number, mu: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` (whole number) | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `mu` | `number` | events (expected count) | The expected number of events. | A finite number from 0 to 10,000,000. |
- **Result:** `number`. The probability of `n` events or more, from 0 to 1.
- **Errors:** the call throws `PhysStatsError`. `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`invalid_input`).
  - `invalid_input`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `bad_call` (status 100): a count is not an exact whole number. Pass an integer.
- **Example:**

  ```js
  console.log(stats.f64.poissonSf(10, 3.2));
  console.log(stats.f32.poissonSf(10, 3.2));
  ```

  ```text
  0.0017618878681846266
  0.0017618857091292739
  ```

- **Method:** It uses the upper tail directly, so a small tail keeps its digits.

### `onoffPBi`

- **In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:** `stats.f64.onoffPBi(nOn, nOff, tau)` or `stats.f32.onoffPBi(nOn, nOff, tau)`. Type: `onoffPBi(nOn: number, nOff: number, tau: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `number` (whole number) | events | The events counted in the on region. | A whole number, 0 to 1,000,000. |
  | `nOff` | `number` (whole number) | events | The events counted in the off region. | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | The ratio of the off exposure to the on exposure. | A finite number above 0. |
- **Result:** `number`, the p-value, from 0 to 1. A count of 0 on gives 1.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`). A measured input (a record with `stdDev`) throws `bad_call`: this function has no measured form.
- **Example:**

  ```js
  console.log(stats.f64.onoffPBi(10, 5, 2));
  console.log(stats.f32.onoffPBi(10, 5, 2));
  ```

  ```text
  0.008504271440326424
  0.008504278026521206
  ```

- **Method:** It sums the binomial tail of `nOn` out of `nOn + nOff` events, with the chance `1 / (1 + tau)`.

### `onoffZBi`

- **In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:** `stats.f64.onoffZBi(nOn, nOff, tau)` or `stats.f32.onoffZBi(nOn, nOff, tau)`. Type: `onoffZBi(nOn: number, nOff: number, tau: number): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nOn` | `number` (whole number) | events | The events counted in the on region. | A whole number, 0 to 1,000,000. |
  | `nOff` | `number` (whole number) | events | The events counted in the off region. | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | The ratio of the off exposure to the on exposure. | A finite number above 0. |
- **Result:** `number`, the significance in standard deviations. It is negative when the count is below the background.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range (`invalid_input`), or `nOn` is 0 and there is no value (`no_value`). A measured input throws `bad_call`.
- **Example:**

  ```js
  console.log(stats.f64.onoffZBi(10, 5, 2));
  console.log(stats.f32.onoffZBi(10, 5, 2));
  ```

  ```text
  2.3865230117372382
  2.3865227699279785
  ```

- **Method:** It turns the p-value of `onoffPBi` into a normal significance, from the smaller tail.

### `fcGaussAcceptance`

- **In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:** `stats.f64.fcGaussAcceptance(m, cl)` or `stats.f32.fcGaussAcceptance(m, cl)`. Type: `fcGaussAcceptance(m: number, cl: number): Ends`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `number` | standard deviations | The true mean, which is not below 0. | A finite number, 0 or more. |
  | `cl` | `number` | fraction | The confidence level (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `Ends`, a frozen object with `lower` and `upper`, the ends of the range, in the unit of `m`.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`). A measured input throws `bad_call`.
- **Example:**

  ```js
  console.log(stats.f64.fcGaussAcceptance(1, 0.9));
  console.log(stats.f32.fcGaussAcceptance(1, 0.9));
  ```

  ```text
  { lower: -0.7312508088412646, upper: 2.5692359980839496 }
  { lower: -0.7312506437301636, upper: 2.5692358016967773 }
  ```

- **Method:** It takes the values with the highest likelihood ratio until the range holds `cl` of the probability.

### `fcGaussInterval`

- **In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:** `stats.f64.fcGaussInterval(x, cl)` or `stats.f32.fcGaussInterval(x, cl)`. Type: `fcGaussInterval(x: number, cl: number): Ends`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | standard deviations | The measured value. | Any finite number. |
  | `cl` | `number` | fraction | The confidence level (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `Ends`, a frozen object with `lower` and `upper`, the ends of the interval, in the unit of `x`.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the interval has no value (`no_value`). A measured input throws `bad_call`.
- **Example:**

  ```js
  console.log(stats.f64.fcGaussInterval(1, 0.9));
  console.log(stats.f32.fcGaussInterval(1, 0.9));
  ```

  ```text
  { lower: 0, upper: 2.6448536269514724 }
  { lower: 0, upper: 2.6448535919189453 }
  ```

- **Method:** It finds the means whose acceptance range holds `x`.

### `fcGaussIntervalSigma`

- **In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:** `stats.f64.fcGaussIntervalSigma(x, sigma, cl)` or `stats.f32.fcGaussIntervalSigma(x, sigma, cl)`. Type: `fcGaussIntervalSigma(x: number, sigma: number, cl: number): Ends`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | unit of the measurement | The measured value. | Any finite number. |
  | `sigma` | `number` | unit of the measurement | The standard deviation of the measurement. | A finite number above 0. |
  | `cl` | `number` | fraction | The confidence level (0.9 means 90 percent). | A finite number above 0 and below 1. |
- **Result:** `Ends`, a frozen object with `lower` and `upper`, the ends of the interval, in the unit of `x`.
- **Errors:** the call throws `PhysStatsError`. an input is outside its allowed range or is not a finite number (`invalid_input`), or the interval has no value (`no_value`). A measured input throws `bad_call`.
- **Example:**

  ```js
  console.log(stats.f64.fcGaussIntervalSigma(2, 2, 0.9));
  console.log(stats.f32.fcGaussIntervalSigma(2, 2, 0.9));
  ```

  ```text
  { lower: 0, upper: 5.289707253902945 }
  { lower: 0, upper: 5.289707183837891 }
  ```

- **Method:** It scales `x` by `sigma`, runs `fcGaussInterval` and scales the result back.

## Errors

A failed call throws `PhysStatsError`. It is a subclass of `Error`. It has these members:

- `status` (`number`): the full status of the call. It is the kind plus 256 times the position of the bad input (counted from 1). For example, 513 means kind 1 on input 2.
- `code` (`string`): the name of the kind, for example `invalid_input`.
- `input` (`string`): the name of the input that caused the error. It can be empty.
- `reason` (`string`): a short text that says what is wrong.

| `code` | Status kind | When it is thrown |
|---|---:|---|
| `invalid_input` | 1 | An input is outside its limits, or is NaN or infinite. |
| `no_value` | 2 | The inputs are valid, but the result is not a usable number. |
| `bad_call` | 100 | The function name is unknown, the number of arguments is wrong, a count is not an exact whole number, or there are more than 16,777,216 values. |

The other kinds of the C library (`null_pointer`, `panic`, `unknown_error`) do not come to JavaScript through the wrapper. A panic inside the module is a `WebAssembly.RuntimeError`. `STATUS` is a frozen object with `OK` (0) and `BAD_CALL` (100).

## Number types

Plain calls use JavaScript numbers. Each bound function also has `F32`, `Ratio` and `I64`
endings, on both precision objects. `F32` rounds real inputs with `Math.fround`, computes with
the existing single-precision binding and returns single-precision results as JavaScript numbers.
Counts stay exact whole numbers.

`Ratio` accepts each real input as a signed 64-bit `bigint` or `{ num, den }` with signed
64-bit `bigint` parts. You can mix these inputs. `I64` accepts only `bigint` real inputs.
The denominator must be nonzero. An integer that cannot be represented exactly by a JavaScript
number, including `2n ** 53n + 1n`, raises `PhysStatsError` before the module is called.
Noninteger ratios are rounded once to the nearest double, with ties to even. A call on `f32`
then rounds to single precision. Numeric results and result records keep their plain types.
The current table has no exact-result functions in this binding; such a result would use
`{ num, den }` with `bigint` parts.

```js
console.log(stats.f64.normalSfF32(0));
// 0.5
console.log(stats.f64.normalSfI64(0n));
// 0.5
console.log(stats.f64.normalSfRatio({ num: 0n, den: 3n }));
// 0.5
console.log(stats.f64.asimovDiscoveryZRatio(0n, { num: 3n, den: 2n }));
// 0
```

Lists use the same forms: real list elements are converted in JavaScript and counts stay
numbers. The existing wasm transport already carries those lists; the core library allocates
nothing. In a Bayes method record, pass the prior fields in the chosen number form too.

The only numerical function in the table without these forms is `onoff_profile_b_batch`:
its caller-owned output and per-item error buffers have no representation in the present
wasm transport. `batch_kernel` selects a kernel and has no real-number forms in the table.

- Counts (`n`, `nOn`, `nOff`) must be exact whole numbers from 0 to 1,000,000. A count that is not a whole number gives `bad_call`. A count above 1,000,000 gives `invalid_input`.
- Poisson means are at most 10,000,000.
- `f64` computes in double precision. `f32` rounds the inputs to single precision, computes in single precision and widens the results to JavaScript numbers.
- A function with one result returns a `number`. A function with a list result returns a frozen object. The TypeScript types of these objects are `PValue` (`{ p, z }`), `ClsValues` (`{ cls_sb, cls_b, cls }`), `ClsExpectedLimits` (`{ minus_2, minus_1, median, plus_1, plus_2 }`), `CountRange` (`{ n_min, n_max }`) and `Interval` (`{ mu_min, mu_max }`).
- The module gives the same result bits as the native Rust build.

## Inputs with an uncertainty

Plain calls do not change. A call with numbers has the same signature, the same errors, the same result type and the same result bits as before. This section is about a second way to call the same function name.

Each real input can be a number or a record `{ value, stdDev }`. Mix them in argument order. Counts (`n`, `nOn`, `nOff`) stay plain numbers. The result has `value`, `stdDev` and `gradient` (the partial derivative for each real input, in argument order), plus `warnings` and `unavailable`. A plain number counts as exact (`stdDev` 0).

| Plain call | Call with a measured input |
|---|---|
| `m.f64.asimovDiscoveryZ(10, 3)` gives `4.257318849772602` | `m.f64.asimovDiscoveryZ({ value: 10, stdDev: 1 }, { value: 3, stdDev: 0.3 })` gives `value` 4.257318849772602, `stdDev` 0.368698532247398 and `gradient` `[0.3444273545242563, -0.4385380401187543]` |

The library treats the inputs as independent. The `stdDev` above is the square root of the sum of `(gradient[i] * stdDev[i])**2`. If two inputs are correlated with coefficient `rho`, take the gradient and add the cross term yourself:

```js
const r = m.f64.asimovDiscoveryZ({ value: 10, stdDev: 1 }, { value: 3, stdDev: 0.3 });
const [g0, g1] = r.gradient;
const variance = (g0 * 1) ** 2 + (g1 * 0.3) ** 2 + 2 * 0.5 * g0 * g1 * 1 * 0.3;
console.log(Math.sqrt(variance)); // 0.3010402939416568 for rho = 0.5
```

Rules:

- Units are kept: the result is in the units of the inputs, and a temperature difference stays a difference.
- A RiceMath `Uncertain` object is rejected with an error that names the lost correlation. Pass `{ value, stdDev }` and use the gradient.
- A `stdDev` that is negative, infinite or `NaN` throws `PhysStatsError` with code `bad_std_dev` and a reason that names `stdDev`. An invalid nominal value or a core error throws the same error as the plain call.
- If the interval of two standard deviations around a valid input leaves its range, or a corner of the function is near, the result is complete and `warnings` has `near_limit: <input>`. The same text goes to `console.warn`.
- If a seam is too near for a safe slope, only the affected outputs are `null`, with a reason in `unavailable`, for example `result.unavailable.z`. If every output is lost, the call throws `PhysStatsError` with code `unavailable`.
- A function with an integer result (`discoveryCount`, `fcAcceptance`) has no measured form and throws `bad_call` for a record.
- A function with a list result returns the same fields as the plain call; each field has `value`, `stdDev`, `gradient` and `warnings`, or is `null`.

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

## Accuracy

The library was compared with trusted reference values. The check has 532 rows for `f64` and 517 rows for `f32`. Each row checks one result value or one expected error.

- The main reference is a calculation in 60 digits with the `mpmath` program. Where the `scipy` and `numpy` programs have the same function, their `f64` results were compared too.
- Each row has a bound: the error must stay below a small multiple of the rounding step of the type, scaled to the size of the result.
- The largest error found is 3095000000.0 rounding steps for `f64` (function `onoff_q`) and 8389000.0 rounding steps for `f32` (function `onoff_q`). Every row is inside its bound.
- This is a check against references. It is not a promise for every possible input.

The batch functions `onoff_profile_b_batch` and `batch_kernel` are in the Rust library only.
Not in this language: onoff_profile_b_batch, batch_kernel, count_ratio_interval, hardness_ratio_interval

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

Newest first. This list holds only what a JavaScript or TypeScript user can see. The [full change log](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md) has all releases.

- **Unreleased:** a plain-language page for the library and for each function, with an example for each function. It adds `cash`, `cstat`, `cstatExpected`, `wstat`, `onoffPBi`, `onoffZBi`, `fcGaussAcceptance`, `fcGaussInterval` and `fcGaussIntervalSigma`.
- **0.1.1 (2026-12-10):** first release of the npm package `@ricemath/phys-stats`. It gives the same 30 functions (the six fraction functions came after it) as a WebAssembly module, with `f64` and `f32` calls.

## Help

Found a fault, or have a question? Open an issue at [the issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

## Technical notes

These notes are for people who maintain the binding.

### Build from a checkout

The owner installs the target once with `rustup target add wasm32-unknown-unknown`. From the repository root, build with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-phys-stats-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm`. To run the checked example from a checkout:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm
```

### Rules of the module

- Use one instance per thread. Calls share the argument, result and error storage of the instance. Read a result before the next call, and do not call again from inside a call.
- The module import list is empty: no WASI, no JavaScript function and no imported memory. The wrapper has no imports and makes no network request.
- The ABI accepts at most 16,777,216 argument values. A larger count returns `bad_call` (status 100).
- No wasm-bindgen is used. The module exports its linear `memory` and the functions `rm_physstats_wasm_args`, `_call`, `_call_f32`, `_result_ptr`, `_result_len`, `_error_ptr`, `_function_count`, `_function_name`, `_status_name` and `_version`.
- Call order: `args(count)`, write the arguments as `f64` values, `call(number)` or `call_f32(number)`, check the status, then read `result_len()` values at `result_ptr()`. Create the JavaScript views again after any call that can grow memory.
- `error_ptr()` points to the C `RmPhysstatsErrorDetail` record (208 bytes, aligned to 8). Success sets every field to zero. A failure replaces the whole record.
- Function numbers follow the C declaration order: `asimov_discovery_z` is 0, and `central_interval` is 29. The index of a name in `functionNames` is its number.

### Checks in `tools/gate.sh`

- `wasm/tests/check-types.mjs` compares the JavaScript exports with the type declarations in both directions.
- `wasm/tests/replay.mjs` replays every row of the generated test data through `load` and `call`. It compares result bits (including NaN), the full status and the detail field. It prints `wasm replay: 1049 fixture rows with equal bits` (532 `f64` rows and 517 `f32` rows).
- `wasm/tests/readme.mjs` runs the Node examples of this page and every function example, and compares each output with the page.
- `wasm/js/example.mjs` is the example of [docs/wasm.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/wasm.md). The gate compares its output with the block in that file.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

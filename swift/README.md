# ricemath-phys-stats for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

This package is a Swift 6 package for Linux. It calls the C library of this project, and the C library does all the calculation. The parts for iPhone and Mac are not in this release.
The Swift names use argument labels. A call that fails throws an error, and each result has field names.

## Install

If the registry does not have this version, build the C library with `cargo`, then use a path dependency on the `swift/` folder of this repository. You need Swift 6 on Linux and Rust (`cargo`).

```sh
cargo build --release -p ricemath-phys-stats-capi
```

In the `Package.swift` of your program, add the dependency and the product:

```swift
dependencies: [
    .package(path: "/absolute/path/to/ricemath-phys-stats/swift"),
],
targets: [
    .executableTarget(
        name: "YourProgram",
        dependencies: [.product(name: "RiceMathPhysStats", package: "swift")]
    ),
]
```

Give the linker the folder of the C library, and the run time the same folder:

```sh
swift build \
  -Xlinker -L/absolute/path/to/ricemath-phys-stats/target/release \
  -Xlinker -rpath -Xlinker /absolute/path/to/ricemath-phys-stats/target/release
```

The package has no other dependency.

## Complete example

Save this as `main.swift` in the folder `Sources/YourProgram`:

```swift
import Foundation
import RiceMathPhysStats

do {
    print("Normal upper tail at zero = \(try PhysStats.normalSf(z: 0.0))")
    let result = try PhysStats.discoveryPValue(n: 10, b: 3.2)
    print(String(format: "p = %.6e", result.p))
    print(String(format: "Z = %.4f", result.z))
    let wilson = try PhysStats.fractionIntervalWilson(k: 3, n: 10, cl: 0.9)
    print(String(format: "Wilson interval = %.4f to %.4f", wilson.lower, wilson.upper))
    let cash = try PhysStats.cash(counts: [3, 0, 12, 5], model: [2.5, 1.25, 9.0, 6.5])
    print(String(format: "Cash = %.4f", cash))
    let tail = try PhysStats.normalSf(z: Measured(value: 0.5, stdDev: 0.1))
    print(String(format: "Tail with deviation = %.4f +/- %.4f", tail.value, tail.stdDev))
    _ = try PhysStats.zFromP(p: -1.0)
} catch let error as PhysStatsError {
    print("\(error.kind): \(error.detail.field)")
}
```

Build it with the command above and run the program. It prints:

```output
Normal upper tail at zero = 0.5
p = 1.761888e-03
Z = 2.9179
Wilson interval = 0.1269 to 0.5583
Cash = -38.4492
Tail with deviation = 0.3085 +/- 0.0352
invalidInput: p
```

## Errors

Each call returns a value or throws `PhysStatsError`. The error has `kind` and `detail`.
`kind` is one of `ok`, `invalidInput`, `noValue`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`.
`detail` has `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
The example catches an invalid p-value and prints the kind and the name of the input in `field`.
An array with the wrong length throws `invalidInput` with the name of the input in `field`. No call returns a status code.
`PhysStats.errorKind(_:)`, `PhysStats.errorKindName(_:)` and `PhysStats.version()` give the kind and the name of an error code and the version of the C library.

## Results with a standard deviation and a note

Use the `Measured` form when an input has a standard deviation: `Measured(value: 0.5, stdDev: 0.1)` is a value with a standard deviation, and `Measured(value: 0.5)` is an exact value.
A call with `Measured` inputs returns an `UncertainResult` with `value`, `stdDev` and `note`.
`value` is the same number that the plain call gives. `stdDev` is the first-order standard deviation of the result. `note` is `nil` or a text.
A note says that the interval of two standard deviations leaves the range of an input or lies near a corner, so `stdDev` is less sure. The result is complete and valid.
A function with more than one output returns an array of `UncertainResult`. A call with an output that is lost throws the error kind `unavailable`.
The call with the name ending in `Propagate` takes arrays: `values`, `stdDevs` and an optional `correlation` matrix (row by row, default `nil`, no correlation). It returns a `PropagationResult` with `outputs` and `gradient`; the gradient has one row for each output and one column for each real input.
The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, notes, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

## Types, units and threads

Use `Double` for the 64-bit form and `Float` for the 32-bit form; the two forms have the same name. Counts are `UInt32` from 0 to 1,000,000. Means are expected event counts. Probabilities and ratios have no unit. A significance is in Gaussian standard deviations.
The input names follow the mathematics: `sigma_b` is `sigmaB`.
Results with more than one number are structs with field names: `PValueZ(p, z)`, `Interval(lower, upper)`, `CountInterval(lower, upper)`, `ClsValues(clsb, clb, cls)`, `ExpectedLimits(minusTwoSigma, minusOneSigma, median, plusOneSigma, plusTwoSigma)` and `RatioInterval(lower, upper)`; `upper` of a `RatioInterval` is `nil` when the upper limit does not exist. The 32-bit forms have the suffix `F32`. All result types are `Sendable`.
A call can run on many threads. A C function that the Swift package does not have is a line in `swift/not-in-this-package.tsv`; today this list is empty.

<!-- generated: functions begin -->

## Function table

Each line is one function. The `Double` form and the `Float` form share the line. The `Measured` form takes a value and a standard deviation for each real input.

| Function | Forms | Inputs and units | Result and unit |
|---|---|---|---|
| `asimovDiscoveryZ` | `Double`, `Float`, `Measured`, `asimovDiscoveryZPropagate`, `MeasuredF32`, `Float` arrays | `s`: the expected signal count; `b`: the expected background count | The expected discovery significance, in standard deviations |
| `asimovDiscoveryZUnc` | `Double`, `Float`, `Measured`, `asimovDiscoveryZUncPropagate`, `MeasuredF32`, `Float` arrays | `s`: the expected signal count; `b`: the expected background count; `sigma_b`: the uncertainty of the background count | The expected discovery significance, in standard deviations |
| `asimovExclusionZ` | `Double`, `Float`, `Measured`, `asimovExclusionZPropagate`, `MeasuredF32`, `Float` arrays | `s`: the expected signal count; `b`: the expected background count | The expected exclusion significance, in standard deviations |
| `betaCdf` | `Double`, `Float` | `x`: a number from 0 to 1; `a`: the first shape, finite, above 0, at most 2,000,000; `b`: the second shape, finite, above 0, at most 2,000,000 | The regularized incomplete beta function, a number from 0 to 1 |
| `betaQuantile` | `Double`, `Float` | `p`: a probability, above 0 and below 1; `a`: the first shape, above 0, at most 2,000,000; `b`: the second shape, above 0, at most 2,000,000 | The smallest `x` of the float type with `beta_cdf(x, a, b) >= p` |
| `cash` | `Double`, `Float` | `counts`: the observed counts per bin; `model`: the expected count per bin | `C = 2 sum (m - n ln m)`, no unit |
| `centralInterval` | `Double`, `Float`, `Measured`, `centralIntervalPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | A pair `[low, high]` of expected counts |
| `clsExpectedLimits` | `Double`, `Float`, `Measured`, `clsExpectedLimitsPropagate`, `MeasuredF32`, `Float` arrays | `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | Five limits as expected counts, from the lowest band to the highest band, with the median in the middle |
| `clsFromQ` | `Double`, `Float`, `Measured`, `clsFromQPropagate`, `MeasuredF32`, `Float` arrays | `q`: the test statistic of the data; `q_asimov`: the test statistic of the Asimov data | CLs, a number from 0 to 1 |
| `clsUpperLimit` | `Double`, `Float`, `Measured`, `clsUpperLimitPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The upper limit of the signal, as an expected count |
| `clsValues` | `Double`, `Float`, `Measured`, `clsValuesPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `s`: the expected signal count; `b`: the expected background count; The sum `s + b` must also be at most 10,000,000 | Three values `[CLs+b, CLb, CLs]` |
| `countRatioInterval` | `Double`, `Float` | `a`, `b`: the two counts; `exposure_a`, `exposure_b`: the exposure of each count; `cl`: the central confidence level, above 0 and below 1; `method`: `Exact`, `Wilson`, or `Bayes` with its two prior parameters | `(low, high)` for `(a / exposure_a) / (b / exposure_b)` |
| `cstat` | `Double`, `Float` | `counts`: the observed counts per bin; `model`: the expected count per bin | A number, 0 or more |
| `cstatExpected` | `Double`, `Float` | `model`: the expected counts | `[mean, variance]`, two numbers |
| `discoveryCount` | `Double`, `Float` | `b`: the expected background count; `z`: the significance you want, in standard deviations | The smallest whole count that reaches the significance |
| `discoveryPValue` | `Double`, `Float`, `Measured`, `discoveryPValuePropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `b`: the expected background count | A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations |
| `expectedClsLimit` | `Double`, `Float`, `Measured`, `expectedClsLimitPropagate`, `MeasuredF32`, `Float` arrays | `sigma`: the spread of the signal estimate; `cl`: the confidence level, as a fraction (0.9 means 90 percent); `n_sigma`: the band, in standard deviations from the median (0 is the median) | The expected limit, in the unit of `sigma` |
| `fcAcceptance` | `Double`, `Float` | `mu`: the signal mean you test; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | A pair `[low, high]` of whole counts |
| `fcGaussAcceptance` | `Double`, `Float` | `m`: the true mean; `cl`: the confidence level | a pair `[x1, x2]` of the same type, the lowest and the highest accepted value |
| `fcGaussInterval` | `Double`, `Float` | `x`: the measured value; `cl`: the confidence level | a pair `[lo, hi]` of the same type, in the units of the standard deviation |
| `fcGaussIntervalSigma` | `Double`, `Float` | `x`: the measured value; `sigma`: the standard deviation of the measurement; `cl`: the confidence level | a pair `[lo, hi]` of the same type, in the unit of `x` |
| `fcInterval` | `Double`, `Float`, `Measured`, `fcIntervalPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent); `step`: the spacing of the signal values to try; `mu_max`: the largest signal value to try | A pair `[low, high]` of signal values on the grid |
| `fractionIntervalBayes` | `Double`, `Float` | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1; `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000 | `[low, high]`, two numbers from 0 to 1 |
| `fractionIntervalExact` | `Double`, `Float` | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1 | `[low, high]`, two numbers from 0 to 1 |
| `fractionIntervalWilson` | `Double`, `Float` | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1 | `[low, high]`, two numbers from 0 to 1 |
| `fractionMedianBayes` | `Double`, `Float` | `k`: the number of successes; `n`: the number of trials; `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000 | The median, a number from 0 to 1 |
| `grossVitellsPGlobal` | `Double`, `Float`, `Measured`, `grossVitellsPGlobalPropagate`, `MeasuredF32`, `Float` arrays | `q`: the test statistic of the peak; `n_ref`: the expected number of up-crossings at the level `q_ref`; `q_ref`: the reference level | The global p-value bound |
| `hardnessRatioInterval` | `Double`, `Float` | `hard`, `soft`: the hard and soft counts, as `a` and `b` above; `exposure_hard`, `exposure_soft`, `cl`, `method`: as above | `[low, high]`, two numbers from -1 to 1 |
| `liMaZ` | `Double`, `Float`, `Measured`, `liMaZPropagate`, `MeasuredF32`, `Float` arrays | `n_on`: the count in the signal region; `n_off`: the count in the control region; `alpha`: the ratio of the exposure of the signal region to that of the control region | The significance in standard deviations |
| `lowerLimit` | `Double`, `Float`, `Measured`, `lowerLimitPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The lower limit of the mean, as an expected count |
| `lrDiscoveryZ` | `Double`, `Float`, `Measured`, `lrDiscoveryZPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `b`: the expected background count | The significance in standard deviations |
| `normalCdf` | `Double`, `Float`, `Measured`, `normalCdfPropagate`, `MeasuredF32`, `Float` arrays | `z`: the distance from the middle, in standard deviations | The lower-tail probability, from 0 to 1 |
| `normalSf` | `Double`, `Float`, `Measured`, `normalSfPropagate`, `MeasuredF32`, `Float` arrays | `z`: the distance from the middle, in standard deviations | The upper-tail probability, from 0 to 1 |
| `onoffPBi` | `Double`, `Float` | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure | type `T`, the p-value in 0 to 1 |
| `onoffProfileB` | `Double`, `Float`, `Measured`, `onoffProfileBPropagate`, `MeasuredF32`, `Float` arrays | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure; `s`: the fixed signal count | The fitted background in the signal region, as an expected count |
| `onoffQ` | `Double`, `Float`, `Measured`, `onoffQPropagate`, `MeasuredF32`, `Float` arrays | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure; `s`: the signal count to test | The test statistic `q`, 0 or more |
| `onoffZBi` | `Double`, `Float` | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure | type `T`, the significance in standard deviations |
| `pValueFromQ` | `Double`, `Float`, `Measured`, `pValueFromQPropagate`, `MeasuredF32`, `Float` arrays | `q`: the test statistic | A pair `[p, z]`: the p-value and the significance in standard deviations |
| `pValueQTilde` | `Double`, `Float`, `Measured`, `pValueQTildePropagate`, `MeasuredF32`, `Float` arrays | `q`: the test statistic; `mu_over_sigma`: the tested signal divided by its spread | A pair `[p, z]`: the p-value and the significance in standard deviations |
| `poissonCdf` | `Double`, `Float`, `Measured`, `poissonCdfPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `mu`: the expected number of events | The probability of `n` events or fewer, from 0 to 1 |
| `poissonPmf` | `Double`, `Float`, `Measured`, `poissonPmfPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `mu`: the expected number of events | The probability of exactly `n` events, from 0 to 1 |
| `poissonSf` | `Double`, `Float`, `Measured`, `poissonSfPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `mu`: the expected number of events | The probability of `n` events or more, from 0 to 1 |
| `sidakPGlobal` | `Double`, `Float`, `Measured`, `sidakPGlobalPropagate`, `MeasuredF32`, `Float` arrays | `p_local`: the local p-value; `trials`: the number of independent trials | The global p-value, from 0 to 1 |
| `trialsFactor` | `Double`, `Float`, `Measured`, `trialsFactorPropagate`, `MeasuredF32`, `Float` arrays | `q`: the test statistic of the peak; `n_ref`: the expected number of up-crossings at the level `q_ref`; `q_ref`: the reference level | The ratio of the global p-value to the local p-value |
| `upperLimit` | `Double`, `Float`, `Measured`, `upperLimitPropagate`, `MeasuredF32`, `Float` arrays | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The upper limit of the mean, as an expected count |
| `wstat` | `Double`, `Float` | `on_counts`: the counts in the signal region; `off_counts`: the counts in the control region; `tau`: the control exposure divided by the signal exposure; `model_signal`: the expected signal per bin | A number, 0 or more |
| `zFromP` | `Double`, `Float`, `Measured`, `zFromPPropagate`, `MeasuredF32`, `Float` arrays | `p`: the p-value (a probability) | The significance `z`, in standard deviations |

## Functions

### asimovDiscoveryZ

```swift
public static func asimovDiscoveryZ(s: Double, b: Double) throws -> Double
public static func asimovDiscoveryZ(s: Float, b: Float) throws -> Float
public static func asimovDiscoveryZ(s: Measured, b: Measured) throws -> UncertainResult
public static func asimovDiscoveryZPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### asimovDiscoveryZUnc

```swift
public static func asimovDiscoveryZUnc(s: Double, b: Double, sigmaB: Double) throws -> Double
public static func asimovDiscoveryZUnc(s: Float, b: Float, sigmaB: Float) throws -> Float
public static func asimovDiscoveryZUnc(s: Measured, b: Measured, sigmaB: Measured) throws -> UncertainResult
public static func asimovDiscoveryZUncPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.
- `sigma_b`: the uncertainty of the background count. No unit. A finite number, 0 or more.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### asimovExclusionZ

```swift
public static func asimovExclusionZ(s: Double, b: Double) throws -> Double
public static func asimovExclusionZ(s: Float, b: Float) throws -> Float
public static func asimovExclusionZ(s: Measured, b: Measured) throws -> UncertainResult
public static func asimovExclusionZPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### betaCdf

```swift
public static func betaCdf(x: Double, a: Double, b: Double) throws -> Double
public static func betaCdf(x: Float, a: Float, b: Float) throws -> Float
```

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:**
- `x`: a number from 0 to 1.
- `a`: the first shape, finite, above 0, at most 2,000,000.
- `b`: the second shape, finite, above 0, at most 2,000,000.

**Result:** The regularized incomplete beta function, a number from 0 to 1. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the series does not converge (`Error::NoValue`).

**Method:** It sums a continued fraction and uses the mirror form `1 - I(1-x; b, a)` for large `x`.

### betaQuantile

```swift
public static func betaQuantile(p: Double, a: Double, b: Double) throws -> Double
public static func betaQuantile(p: Float, a: Float, b: Float) throws -> Float
```

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:**
- `p`: a probability, above 0 and below 1.
- `a`: the first shape, above 0, at most 2,000,000.
- `b`: the second shape, above 0, at most 2,000,000.

**Result:** The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is below the smallest normal number (`Error::NoValue`).

**Method:** It halves the range 0 to 1 until no float lies between the ends.

### cash

```swift
public static func cash(counts: [UInt32], model: [Double]) throws -> Double
public static func cash(counts: [UInt32], model: [Float]) throws -> Float
```

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** `C = 2 sum (m - n ln m)`, no unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).

**Method:** It sums the Poisson log-likelihood terms that depend on the model.

### centralInterval

```swift
public static func centralInterval(n: UInt32, cl: Double) throws -> Interval
public static func centralInterval(n: UInt32, cl: Float) throws -> IntervalF32
public static func centralInterval(n: UInt32, cl: Measured) throws -> [UncertainResult]
public static func centralIntervalPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It puts half of the missing probability in each tail.

### clsExpectedLimits

```swift
public static func clsExpectedLimits(b: Double, cl: Double) throws -> ExpectedLimits
public static func clsExpectedLimits(b: Float, cl: Float) throws -> ExpectedLimitsF32
public static func clsExpectedLimits(b: Measured, cl: Measured) throws -> [UncertainResult]
public static func clsExpectedLimitsPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### clsFromQ

```swift
public static func clsFromQ(q: Double, qAsimov: Double) throws -> Double
public static func clsFromQ(q: Float, qAsimov: Float) throws -> Float
public static func clsFromQ(q: Measured, qAsimov: Measured) throws -> UncertainResult
public static func clsFromQPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

### clsUpperLimit

```swift
public static func clsUpperLimit(n: UInt32, b: Double, cl: Double) throws -> Double
public static func clsUpperLimit(n: UInt32, b: Float, cl: Float) throws -> Float
public static func clsUpperLimit(n: UInt32, b: Measured, cl: Measured) throws -> UncertainResult
public static func clsUpperLimitPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the signal, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the search for the root fails (`Error::NoValue`).

**Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### clsValues

```swift
public static func clsValues(n: UInt32, s: Double, b: Double) throws -> ClsValues
public static func clsValues(n: UInt32, s: Float, b: Float) throws -> ClsValuesF32
public static func clsValues(n: UInt32, s: Measured, b: Measured) throws -> [UncertainResult]
public static func clsValuesPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- The sum `s + b` must also be at most 10,000,000.

**Result:** Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `CLb` is too small for the type (`Error::NoValue`).

**Method:** It takes Poisson lower-tail sums and divides them.

### countRatioInterval

```swift
public static func countRatioInterval(a: UInt32, b: UInt32, exposureA: Double, exposureB: Double, cl: Double, method: UInt32, priorA: Double, priorB: Double) throws -> RatioInterval
public static func countRatioInterval(a: UInt32, b: UInt32, exposureA: Float, exposureB: Float, cl: Float, method: UInt32, priorA: Float, priorB: Float) throws -> RatioIntervalF32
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

### cstat

```swift
public static func cstat(counts: [UInt32], model: [Double]) throws -> Double
public static func cstat(counts: [UInt32], model: [Float]) throws -> Float
```

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).

**Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.

### cstatExpected

```swift
public static func cstatExpected(model: [Double]) throws -> Interval
public static func cstatExpected(model: [Float]) throws -> IntervalF32
```

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:**
- `model`: the expected counts. A slice, at least 1, each above 0 and at most 900,000. The values are taken as known, not fitted.

**Result:** `[mean, variance]`, two numbers.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It sums the exact Poisson terms for counts within 12 standard deviations of each mean, plus 40.

### discoveryCount

```swift
public static func discoveryCount(b: Double, z: Double) throws -> UInt32
public static func discoveryCount(b: Float, z: Float) throws -> UInt32
```

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### discoveryPValue

```swift
public static func discoveryPValue(n: UInt32, b: Double) throws -> PValueZ
public static func discoveryPValue(n: UInt32, b: Float) throws -> PValueZF32
public static func discoveryPValue(n: UInt32, b: Measured) throws -> [UncertainResult]
public static func discoveryPValuePropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### expectedClsLimit

```swift
public static func expectedClsLimit(sigma: Double, cl: Double, nSigma: Double) throws -> Double
public static func expectedClsLimit(sigma: Float, cl: Float, nSigma: Float) throws -> Float
public static func expectedClsLimit(sigma: Measured, cl: Measured, nSigma: Measured) throws -> UncertainResult
public static func expectedClsLimitPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).

**Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### fcAcceptance

```swift
public static func fcAcceptance(mu: Double, b: Double, cl: Double) throws -> CountInterval
public static func fcAcceptance(mu: Float, b: Float, cl: Float) throws -> CountIntervalF32
```

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

**Inputs:**
- `mu`: the signal mean you test. An expected count (no unit). A finite number from 0 to 10,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of whole counts. Counts between them are accepted.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`). The sum `mu + b` must also be at most 10,000,000.

**Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### fcGaussAcceptance

```swift
public static func fcGaussAcceptance(m: Double, cl: Double) throws -> Interval
public static func fcGaussAcceptance(m: Float, cl: Float) throws -> IntervalF32
```

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

**It fails when:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).

**Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### fcGaussInterval

```swift
public static func fcGaussInterval(x: Double, cl: Double) throws -> Interval
public static func fcGaussInterval(x: Float, cl: Float) throws -> IntervalF32
```

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

**It fails when:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).

**Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### fcGaussIntervalSigma

```swift
public static func fcGaussIntervalSigma(x: Double, sigma: Double, cl: Double) throws -> Interval
public static func fcGaussIntervalSigma(x: Float, sigma: Float, cl: Float) throws -> IntervalF32
```

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

### fcInterval

```swift
public static func fcInterval(n: UInt32, b: Double, cl: Double, step: Double, muMax: Double) throws -> Interval
public static func fcInterval(n: UInt32, b: Float, cl: Float, step: Float, muMax: Float) throws -> IntervalF32
public static func fcInterval(n: UInt32, b: Measured, cl: Measured, step: Measured, muMax: Measured) throws -> [UncertainResult]
public static func fcIntervalPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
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

**Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

### fractionIntervalBayes

```swift
public static func fractionIntervalBayes(k: UInt32, n: UInt32, cl: Double, priorA: Double, priorB: Double) throws -> Interval
public static func fractionIntervalBayes(k: UInt32, n: UInt32, cl: Float, priorA: Float, priorB: Float) throws -> IntervalF32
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

### fractionIntervalExact

```swift
public static func fractionIntervalExact(k: UInt32, n: UInt32, cl: Double) throws -> Interval
public static func fractionIntervalExact(k: UInt32, n: UInt32, cl: Float) throws -> IntervalF32
```

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1. `low` is 0 for `k = 0` and `high` is 1 for `k = n`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile has no value (`Error::NoValue`).

**Method:** It uses the beta quantiles `beta_quantile(alpha/2, k, n-k+1)` and `beta_quantile(1 - alpha/2, k+1, n-k)`.

### fractionIntervalWilson

```swift
public static func fractionIntervalWilson(k: UInt32, n: UInt32, cl: Double) throws -> Interval
public static func fractionIntervalWilson(k: UInt32, n: UInt32, cl: Float) throws -> IntervalF32
```

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves `(k/n - p)^2 = z^2 p (1-p) / n` for `p`, with `z = z_from_p(alpha/2)`, and finds the second root without a subtraction.

### fractionMedianBayes

```swift
public static func fractionMedianBayes(k: UInt32, n: UInt32, priorA: Double, priorB: Double) throws -> Double
public static func fractionMedianBayes(k: UInt32, n: UInt32, priorA: Float, priorB: Float) throws -> Float
```

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. There is no default.

**Result:** The median, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the quantile has no value (`Error::NoValue`).

**Method:** It is the quantile at 1/2 of the posterior of [fraction_interval_bayes](#fraction_interval_bayes).

### grossVitellsPGlobal

```swift
public static func grossVitellsPGlobal(q: Double, nRef: Double, qRef: Double) throws -> Double
public static func grossVitellsPGlobal(q: Float, nRef: Float, qRef: Float) throws -> Float
public static func grossVitellsPGlobal(q: Measured, nRef: Measured, qRef: Measured) throws -> UncertainResult
public static func grossVitellsPGlobalPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### hardnessRatioInterval

```swift
public static func hardnessRatioInterval(hard: UInt32, soft: UInt32, exposureHard: Double, exposureSoft: Double, cl: Double, method: UInt32, priorA: Double, priorB: Double) throws -> RatioInterval
public static func hardnessRatioInterval(hard: UInt32, soft: UInt32, exposureHard: Float, exposureSoft: Float, cl: Float, method: UInt32, priorA: Float, priorB: Float) throws -> RatioIntervalF32
```

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` above.
- `exposure_hard`, `exposure_soft`, `cl`, `method`: as above.

**Result:** `[low, high]`, two numbers from -1 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`. For equal exposure this is `2 p - 1` of the limits of the fraction. A missing upper limit of `r` gives the upper limit 1.

### liMaZ

```swift
public static func liMaZ(nOn: UInt32, nOff: UInt32, alpha: Double) throws -> Double
public static func liMaZ(nOn: UInt32, nOff: UInt32, alpha: Float) throws -> Float
public static func liMaZ(nOn: UInt32, nOff: UInt32, alpha: Measured) throws -> UncertainResult
public static func liMaZPropagate(nOn: UInt32, nOff: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio (equation 17 of Li and Ma).

### lowerLimit

```swift
public static func lowerLimit(n: UInt32, cl: Double) throws -> Double
public static func lowerLimit(n: UInt32, cl: Float) throws -> Float
public static func lowerLimit(n: UInt32, cl: Measured) throws -> UncertainResult
public static func lowerLimitPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

### lrDiscoveryZ

```swift
public static func lrDiscoveryZ(n: UInt32, b: Double) throws -> Double
public static func lrDiscoveryZ(n: UInt32, b: Float) throws -> Float
public static func lrDiscoveryZ(n: UInt32, b: Measured) throws -> UncertainResult
public static func lrDiscoveryZPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio test statistic.

### normalCdf

```swift
public static func normalCdf(z: Double) throws -> Double
public static func normalCdf(z: Float) throws -> Float
public static func normalCdf(z: Measured) throws -> UncertainResult
public static func normalCdfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the error function.

### normalSf

```swift
public static func normalSf(z: Double) throws -> Double
public static func normalSf(z: Float) throws -> Float
public static func normalSf(z: Measured) throws -> UncertainResult
public static func normalSfPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the complementary error function, so small tails stay exact.

### onoffPBi

```swift
public static func onoffPBi(nOn: UInt32, nOff: UInt32, tau: Double) throws -> Double
public static func onoffPBi(nOn: UInt32, nOff: UInt32, tau: Float) throws -> Float
```

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the p-value in 0 to 1. For `n_on = 0` it is 1.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or the incomplete beta function has no value (`Error::NoValue`).

**Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

### onoffProfileB

```swift
public static func onoffProfileB(nOn: UInt32, nOff: UInt32, tau: Double, s: Double) throws -> Double
public static func onoffProfileB(nOn: UInt32, nOff: UInt32, tau: Float, s: Float) throws -> Float
public static func onoffProfileB(nOn: UInt32, nOff: UInt32, tau: Measured, s: Measured) throws -> UncertainResult
public static func onoffProfileBPropagate(nOn: UInt32, nOff: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the fixed signal count. No unit. A finite number, 0 or more.

**Result:** The fitted background in the signal region, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Method:** It solves a quadratic equation in closed form.

### onoffQ

```swift
public static func onoffQ(nOn: UInt32, nOff: UInt32, tau: Double, s: Double) throws -> Double
public static func onoffQ(nOn: UInt32, nOff: UInt32, tau: Float, s: Float) throws -> Float
public static func onoffQ(nOn: UInt32, nOff: UInt32, tau: Measured, s: Measured) throws -> UncertainResult
public static func onoffQPropagate(nOn: UInt32, nOff: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the signal count to test. No unit. A finite number, 0 or more.

**Result:** The test statistic `q`, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Method:** It compares the likelihood at the fitted background with the best fit.

### onoffZBi

```swift
public static func onoffZBi(nOn: UInt32, nOff: UInt32, tau: Double) throws -> Double
public static func onoffZBi(nOn: UInt32, nOff: UInt32, tau: Float) throws -> Float
```

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 1 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the significance in standard deviations. It is negative when the p-value is above 1/2.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`Error::NoValue`).

**Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

### pValueFromQ

```swift
public static func pValueFromQ(q: Double) throws -> PValueZ
public static func pValueFromQ(q: Float) throws -> PValueZF32
public static func pValueFromQ(q: Measured) throws -> [UncertainResult]
public static func pValueFromQPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### pValueQTilde

```swift
public static func pValueQTilde(q: Double, muOverSigma: Double) throws -> PValueZ
public static func pValueQTilde(q: Float, muOverSigma: Float) throws -> PValueZF32
public static func pValueQTilde(q: Measured, muOverSigma: Measured) throws -> [UncertainResult]
public static func pValueQTildePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the asymptotic formula with a boundary at zero signal.

### poissonCdf

```swift
public static func poissonCdf(n: UInt32, mu: Double) throws -> Double
public static func poissonCdf(n: UInt32, mu: Float) throws -> Float
public static func poissonCdf(n: UInt32, mu: Measured) throws -> UncertainResult
public static func poissonCdfPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### poissonPmf

```swift
public static func poissonPmf(n: UInt32, mu: Double) throws -> Double
public static func poissonPmf(n: UInt32, mu: Float) throws -> Float
public static func poissonPmf(n: UInt32, mu: Measured) throws -> UncertainResult
public static func poissonPmfPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It works in logarithms, so large counts do not overflow.

### poissonSf

```swift
public static func poissonSf(n: UInt32, mu: Double) throws -> Double
public static func poissonSf(n: UInt32, mu: Float) throws -> Float
public static func poissonSf(n: UInt32, mu: Measured) throws -> UncertainResult
public static func poissonSfPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

### sidakPGlobal

```swift
public static func sidakPGlobal(pLocal: Double, trials: Double) throws -> Double
public static func sidakPGlobal(pLocal: Float, trials: Float) throws -> Float
public static func sidakPGlobal(pLocal: Measured, trials: Measured) throws -> UncertainResult
public static func sidakPGlobalPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### trialsFactor

```swift
public static func trialsFactor(q: Double, nRef: Double, qRef: Double) throws -> Double
public static func trialsFactor(q: Float, nRef: Float, qRef: Float) throws -> Float
public static func trialsFactor(q: Measured, nRef: Measured, qRef: Measured) throws -> UncertainResult
public static func trialsFactorPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the local p-value is too small for the type (`Error::NoValue`).

**Method:** It divides `gross_vitells_p_global` by the local p-value.

### upperLimit

```swift
public static func upperLimit(n: UInt32, cl: Double) throws -> Double
public static func upperLimit(n: UInt32, cl: Float) throws -> Float
public static func upperLimit(n: UInt32, cl: Measured) throws -> UncertainResult
public static func upperLimitPropagate(n: UInt32, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

### wstat

```swift
public static func wstat(onCounts: [UInt32], offCounts: [UInt32], modelSignal: [Double], tau: Double) throws -> Double
public static func wstat(onCounts: [UInt32], offCounts: [UInt32], modelSignal: [Float], tau: Float) throws -> Float
```

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:**
- `on_counts`: the counts in the signal region. A slice, each 0 to 1,000,000, at least 1.
- `off_counts`: the counts in the control region. Same length.
- `tau`: the control exposure divided by the signal exposure. Finite, above 0.
- `model_signal`: the expected signal per bin. Same length, each 0 or more.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin gives no value (`Error::NoValue`).

**Method:** It sums [onoff_q](#onoff_q) over the bins; each background is at its best value.

### zFromP

```swift
public static func zFromP(p: Double) throws -> Double
public static func zFromP(p: Float) throws -> Float
public static func zFromP(p: Measured) throws -> UncertainResult
public static func zFromPPropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> PropagationResult
```

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_sigma_u, fc_gauss_interval_u, fraction_interval_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, fraction_median_bayes_u, onoff_p_bi_u, onoff_z_bi_u, batch_kernel, onoff_profile_b_batch

<!-- generated: functions end -->

## Release notes

No release yet. If the registry does not have this version, build it from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

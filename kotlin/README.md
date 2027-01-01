# ricemath-phys-stats for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

This package is a thin layer over the Java package. It needs a Java virtual machine of version 22 or later (desktop or server). It does not run on Android.
The Kotlin names use named and default arguments, and each result has field names. The package does no calculation and makes no native call of its own: every call goes to the Java classes, and these call the C library.

## Install

```kotlin
repositories { mavenCentral() }
dependencies { implementation("com.ricemath:ricemath-phys-stats:0.1.2") }
```

If the registry does not have this version, build it from the source folder of this repository. You need Java 22 or later (`javac`), `kotlinc` and Rust (`cargo`).

```sh
cargo build --release -p ricemath-phys-stats-capi
mkdir -p target/kotlin/java target/kotlin/main
javac --release 22 -d target/kotlin/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/main kotlin/src/main/kotlin/com/ricemath/physstats/kotlin/*.kt
```

Put `target/kotlin/main`, `target/kotlin/java` and `kotlin-stdlib.jar` on the class path. Set the system property `ricemath.phys-stats.lib` to the full path of the C library that `cargo build` made in `target/release/`. Run your program with native access enabled:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.phys-stats.lib=/absolute/path/libricemath_phys_stats_capi.so \
  -cp 'target/kotlin/main:target/kotlin/java:kotlin-stdlib.jar:your-classes' ExampleKt
```

On macOS use `libricemath_phys_stats_capi.dylib`. On Windows use `ricemath_phys_stats_capi.dll` and `;` between class path entries.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.physstats.kotlin.PhysStats
import com.ricemath.physstats.kotlin.PhysStatsException
import com.ricemath.physstats.kotlin.measured

fun main() {
    println("Normal upper tail at zero = ${PhysStats.normalSf(0.0)}")
    val result = PhysStats.discoveryPValue(n = 10, b = 3.2)
    println("p = %.6e".format(java.util.Locale.ROOT, result.p))
    println("Z = %.4f".format(java.util.Locale.ROOT, result.z))
    val wilson = PhysStats.fractionIntervalWilson(k = 3, n = 10, cl = 0.9)
    println("Wilson interval = %.4f to %.4f".format(java.util.Locale.ROOT, wilson.lower, wilson.upper))
    val cash = PhysStats.cash(intArrayOf(3, 0, 12, 5), doubleArrayOf(2.5, 1.25, 9.0, 6.5))
    println("Cash = %.4f".format(java.util.Locale.ROOT, cash))
    val tail = PhysStats.normalSf(measured(0.5, 0.1))
    println("Tail with deviation = %.4f +/- %.4f".format(java.util.Locale.ROOT, tail.value, tail.stdDev))
    try {
        PhysStats.zFromP(-1.0)
    } catch (error: PhysStatsException) {
        println("${error.kind()}: ${error.detail().field}")
    }
}
```

Compile it with `kotlinc -jvm-target 22 -cp target/kotlin/main:target/kotlin/java -d target/kotlin/example Example.kt`. Run it with the command above, with `ExampleKt` as the class. It prints:

```output
Normal upper tail at zero = 0.5
p = 1.761888e-03
Z = 2.9179
Wilson interval = 0.1269 to 0.5583
Cash = -38.4492
Tail with deviation = 0.3085 +/- 0.0352
INVALID_INPUT: p
```

## Errors

Each call returns a value or throws `PhysStatsException`. The exception has `kind()` and `detail()`.
`kind()` is one of `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_STD_DEV`, `BAD_CORRELATION` or `UNAVAILABLE`.
`detail()` has `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
The example catches an invalid p-value and prints the kind and the name of the input in `field`.
A list of arrays with the wrong length throws `IllegalArgumentException`. No call returns a status code.

## Results with a standard deviation and a note

Use the `Measured` form when an input has a standard deviation: `measured(0.5, 0.1)` is a value with a standard deviation, and `measured(0.5)` is an exact value.
A call with `Measured` inputs returns an `UncertainResult` with `value`, `stdDev`, `gradient()` and `warnings()`.
`value` is the same number that the plain call gives. `stdDev` is the first-order standard deviation of the result. `gradient()` has one number for each real input.
A warning is a note: it has `kind` and `input`. The note `NEAR_LIMIT` says that the interval of two standard deviations leaves the range of an input, so `stdDev` is less sure. The note `UNAVAILABLE` says that an output has no value.
A function with more than one output returns a `List<UncertainOutput>`. Call `get()` on an output to get its `UncertainResult`; `get()` throws `PhysStatsException` with kind `UNAVAILABLE` when the output has no value, and `reason()` tells why.
The call with the name ending in `Propagate` takes arrays: `values`, `stdDevs` and an optional `correlation` matrix (default `null`, no correlation).
The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

## Types, units and threads

Use `Double` for the 64-bit form and `Float` for the 32-bit form. Counts are `Int` from 0 to 1,000,000. Means are expected event counts. Probabilities and ratios have no unit. A significance is in Gaussian standard deviations.
The input names follow the mathematics, and the Java rule for names applies: `sigma_b` is `sigmaB`.
Results with more than one number are records with field names: `PValueZ(p, z)`, `Interval(lower, upper)`, `CountInterval(lower, upper)`, `ClsValues(clsb, clb, cls)`, `ExpectedLimits(minusTwoSigma, minusOneSigma, median, plusOneSigma, plusTwoSigma)` and `Limits(low, high, kind)`. The 32-bit forms have the suffix `F32`.
A call can run on many threads wherever the C function allows it. A C function that the Java package does not have is a line in `kotlin/not-in-this-package.tsv`.

<!-- generated: functions begin -->

## Function table

Each line is one function. The `Double` form and the `Float` form share the line. The `Measured` form takes a value and a standard deviation for each real input.

| Function | Forms | Inputs and units | Result and unit |
|---|---|---|---|
| `asimovDiscoveryZ` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `asimovDiscoveryZPropagate` (arrays and correlation) | `s`: the expected signal count; `b`: the expected background count | The expected discovery significance, in standard deviations |
| `asimovDiscoveryZI64` | not in this package | none | none |
| `asimovDiscoveryZRatio` | not in this package | none | none |
| `asimovDiscoveryZUnc` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `asimovDiscoveryZUncPropagate` (arrays and correlation) | `s`: the expected signal count; `b`: the expected background count; `sigma_b`: the uncertainty of the background count | The expected discovery significance, in standard deviations |
| `asimovDiscoveryZUncI64` | not in this package | none | none |
| `asimovDiscoveryZUncRatio` | not in this package | none | none |
| `asimovExclusionZ` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `asimovExclusionZPropagate` (arrays and correlation) | `s`: the expected signal count; `b`: the expected background count | The expected exclusion significance, in standard deviations |
| `asimovExclusionZI64` | not in this package | none | none |
| `asimovExclusionZRatio` | not in this package | none | none |
| `betaCdf` | `Double` form, `Float` form | `x`: a number from 0 to 1; `a`: the first shape, finite, above 0, at most 2,000,000; `b`: the second shape, finite, above 0, at most 2,000,000 | The regularized incomplete beta function, a number from 0 to 1 |
| `betaCdfI64` | not in this package | none | none |
| `betaCdfRatio` | not in this package | none | none |
| `betaQuantile` | `Double` form, `Float` form | `p`: a probability, above 0 and below 1; `a`: the first shape, above 0, at most 2,000,000; `b`: the second shape, above 0, at most 2,000,000 | The smallest `x` of the float type with `beta_cdf(x, a, b) >= p` |
| `betaQuantileI64` | not in this package | none | none |
| `betaQuantileRatio` | not in this package | none | none |
| `cash` | `Double` form, `Float` form | `counts`: the observed counts per bin; `model`: the expected count per bin | `C = 2 sum (m - n ln m)`, no unit |
| `centralInterval` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `centralIntervalPropagate` (arrays and correlation) | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | A pair `[low, high]` of expected counts |
| `centralIntervalI64` | not in this package | none | none |
| `centralIntervalRatio` | not in this package | none | none |
| `clsExpectedLimits` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `clsExpectedLimitsPropagate` (arrays and correlation) | `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | Five limits as expected counts, from the lowest band to the highest band, with the median in the middle |
| `clsExpectedLimitsI64` | not in this package | none | none |
| `clsExpectedLimitsRatio` | not in this package | none | none |
| `clsFromQ` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `clsFromQPropagate` (arrays and correlation) | `q`: the test statistic of the data; `q_asimov`: the test statistic of the Asimov data | CLs, a number from 0 to 1 |
| `clsFromQI64` | not in this package | none | none |
| `clsFromQRatio` | not in this package | none | none |
| `clsUpperLimit` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `clsUpperLimitPropagate` (arrays and correlation) | `n`: the number of events you counted; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The upper limit of the signal, as an expected count |
| `clsUpperLimitI64` | not in this package | none | none |
| `clsUpperLimitRatio` | not in this package | none | none |
| `clsValues` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `clsValuesPropagate` (arrays and correlation) | `n`: the number of events you counted; `s`: the expected signal count; `b`: the expected background count; The sum `s + b` must also be at most 10,000,000 | Three values `[CLs+b, CLb, CLs]` |
| `clsValuesI64` | not in this package | none | none |
| `clsValuesRatio` | not in this package | none | none |
| `countRatioInterval` | `Double` form, `Float` form | `a`, `b`: the two counts; `exposure_a`, `exposure_b`: the exposure of each count; `cl`: the central confidence level, above 0 and below 1; `method`: `Exact`, `Wilson`, or `Bayes` with its two prior parameters | `(low, high)` for `(a / exposure_a) / (b / exposure_b)` |
| `countRatioIntervalI64` | not in this package | none | none |
| `countRatioIntervalRatio` | not in this package | none | none |
| `cstat` | `Double` form, `Float` form | `counts`: the observed counts per bin; `model`: the expected count per bin | A number, 0 or more |
| `cstatExpected` | `Double` form, `Float` form | `model`: the expected counts | `[mean, variance]`, two numbers |
| `discoveryCount` | `Double` form, `Float` form | `b`: the expected background count; `z`: the significance you want, in standard deviations | The smallest whole count that reaches the significance |
| `discoveryCountI64` | not in this package | none | none |
| `discoveryCountRatio` | not in this package | none | none |
| `discoveryPValue` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `discoveryPValuePropagate` (arrays and correlation) | `n`: the number of events you counted; `b`: the expected background count | A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations |
| `discoveryPValueI64` | not in this package | none | none |
| `discoveryPValueRatio` | not in this package | none | none |
| `errorKind` | `Double` form | none | text |
| `errorKindName` | `Double` form | none | text |
| `expectedClsLimit` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `expectedClsLimitPropagate` (arrays and correlation) | `sigma`: the spread of the signal estimate; `cl`: the confidence level, as a fraction (0.9 means 90 percent); `n_sigma`: the band, in standard deviations from the median (0 is the median) | The expected limit, in the unit of `sigma` |
| `expectedClsLimitI64` | not in this package | none | none |
| `expectedClsLimitRatio` | not in this package | none | none |
| `fcAcceptance` | `Double` form, `Float` form | `mu`: the signal mean you test; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | A pair `[low, high]` of whole counts |
| `fcAcceptanceI64` | not in this package | none | none |
| `fcAcceptanceRatio` | not in this package | none | none |
| `fcGaussAcceptance` | `Double` form, `Float` form | `m`: the true mean; `cl`: the confidence level | a pair `[x1, x2]` of the same type, the lowest and the highest accepted value |
| `fcGaussAcceptanceI64` | not in this package | none | none |
| `fcGaussAcceptanceRatio` | not in this package | none | none |
| `fcGaussInterval` | `Double` form, `Float` form | `x`: the measured value; `cl`: the confidence level | a pair `[lo, hi]` of the same type, in the units of the standard deviation |
| `fcGaussIntervalI64` | not in this package | none | none |
| `fcGaussIntervalRatio` | not in this package | none | none |
| `fcGaussIntervalSigma` | `Double` form, `Float` form | `x`: the measured value; `sigma`: the standard deviation of the measurement; `cl`: the confidence level | a pair `[lo, hi]` of the same type, in the unit of `x` |
| `fcGaussIntervalSigmaI64` | not in this package | none | none |
| `fcGaussIntervalSigmaRatio` | not in this package | none | none |
| `fcInterval` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `fcIntervalPropagate` (arrays and correlation) | `n`: the number of events you counted; `b`: the expected background count; `cl`: the confidence level, as a fraction (0.9 means 90 percent); `step`: the spacing of the signal values to try; `mu_max`: the largest signal value to try | A pair `[low, high]` of signal values on the grid |
| `fcIntervalI64` | not in this package | none | none |
| `fcIntervalRatio` | not in this package | none | none |
| `fractionIntervalBayes` | `Double` form, `Float` form | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1; `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000 | `[low, high]`, two numbers from 0 to 1 |
| `fractionIntervalBayesI64` | not in this package | none | none |
| `fractionIntervalBayesRatio` | not in this package | none | none |
| `fractionIntervalExact` | `Double` form, `Float` form | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1 | `[low, high]`, two numbers from 0 to 1 |
| `fractionIntervalExactI64` | not in this package | none | none |
| `fractionIntervalExactRatio` | not in this package | none | none |
| `fractionIntervalWilson` | `Double` form, `Float` form | `k`: the number of successes; `n`: the number of trials; `cl`: the central confidence level, above 0 and below 1 | `[low, high]`, two numbers from 0 to 1 |
| `fractionIntervalWilsonI64` | not in this package | none | none |
| `fractionIntervalWilsonRatio` | not in this package | none | none |
| `fractionMedianBayes` | `Double` form, `Float` form | `k`: the number of successes; `n`: the number of trials; `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000 | The median, a number from 0 to 1 |
| `fractionMedianBayesI64` | not in this package | none | none |
| `fractionMedianBayesRatio` | not in this package | none | none |
| `grossVitellsPGlobal` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `grossVitellsPGlobalPropagate` (arrays and correlation) | `q`: the test statistic of the peak; `n_ref`: the expected number of up-crossings at the level `q_ref`; `q_ref`: the reference level | The global p-value bound |
| `grossVitellsPGlobalI64` | not in this package | none | none |
| `grossVitellsPGlobalRatio` | not in this package | none | none |
| `hardnessRatioInterval` | `Double` form, `Float` form | `hard`, `soft`: the hard and soft counts, as `a` and `b` above; `exposure_hard`, `exposure_soft`, `cl`, `method`: as above | `[low, high]`, two numbers from -1 to 1 |
| `hardnessRatioIntervalI64` | not in this package | none | none |
| `hardnessRatioIntervalRatio` | not in this package | none | none |
| `liMaZ` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `liMaZPropagate` (arrays and correlation) | `n_on`: the count in the signal region; `n_off`: the count in the control region; `alpha`: the ratio of the exposure of the signal region to that of the control region | The significance in standard deviations |
| `liMaZI64` | not in this package | none | none |
| `liMaZRatio` | not in this package | none | none |
| `lowerLimit` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `lowerLimitPropagate` (arrays and correlation) | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The lower limit of the mean, as an expected count |
| `lowerLimitI64` | not in this package | none | none |
| `lowerLimitRatio` | not in this package | none | none |
| `lrDiscoveryZ` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `lrDiscoveryZPropagate` (arrays and correlation) | `n`: the number of events you counted; `b`: the expected background count | The significance in standard deviations |
| `lrDiscoveryZI64` | not in this package | none | none |
| `lrDiscoveryZRatio` | not in this package | none | none |
| `normalCdf` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `normalCdfPropagate` (arrays and correlation) | `z`: the distance from the middle, in standard deviations | The lower-tail probability, from 0 to 1 |
| `normalCdfI64` | not in this package | none | none |
| `normalCdfRatio` | not in this package | none | none |
| `normalSf` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `normalSfPropagate` (arrays and correlation) | `z`: the distance from the middle, in standard deviations | The upper-tail probability, from 0 to 1 |
| `normalSfI64` | not in this package | none | none |
| `normalSfRatio` | not in this package | none | none |
| `noteText` | not in this package | none | none |
| `onoffPBi` | `Double` form, `Float` form | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure | type `T`, the p-value in 0 to 1 |
| `onoffPBiI64` | not in this package | none | none |
| `onoffPBiRatio` | not in this package | none | none |
| `onoffProfileB` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `onoffProfileBPropagate` (arrays and correlation) | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure; `s`: the fixed signal count | The fitted background in the signal region, as an expected count |
| `onoffProfileBI64` | not in this package | none | none |
| `onoffProfileBRatio` | not in this package | none | none |
| `onoffQ` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `onoffQPropagate` (arrays and correlation) | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure; `s`: the signal count to test | The test statistic `q`, 0 or more |
| `onoffQI64` | not in this package | none | none |
| `onoffQRatio` | not in this package | none | none |
| `onoffZBi` | `Double` form, `Float` form | `n_on`: the count in the signal region; `n_off`: the count in the control region; `tau`: the ratio of the control exposure to the signal exposure | type `T`, the significance in standard deviations |
| `onoffZBiI64` | not in this package | none | none |
| `onoffZBiRatio` | not in this package | none | none |
| `pValueFromQ` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `pValueFromQPropagate` (arrays and correlation) | `q`: the test statistic | A pair `[p, z]`: the p-value and the significance in standard deviations |
| `pValueFromQI64` | not in this package | none | none |
| `pValueFromQRatio` | not in this package | none | none |
| `pValueQTilde` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `pValueQTildePropagate` (arrays and correlation) | `q`: the test statistic; `mu_over_sigma`: the tested signal divided by its spread | A pair `[p, z]`: the p-value and the significance in standard deviations |
| `pValueQTildeI64` | not in this package | none | none |
| `pValueQTildeRatio` | not in this package | none | none |
| `poissonCdf` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `poissonCdfPropagate` (arrays and correlation) | `n`: the number of events you counted; `mu`: the expected number of events | The probability of `n` events or fewer, from 0 to 1 |
| `poissonCdfI64` | not in this package | none | none |
| `poissonCdfRatio` | not in this package | none | none |
| `poissonPmf` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `poissonPmfPropagate` (arrays and correlation) | `n`: the number of events you counted; `mu`: the expected number of events | The probability of exactly `n` events, from 0 to 1 |
| `poissonPmfI64` | not in this package | none | none |
| `poissonPmfRatio` | not in this package | none | none |
| `poissonSf` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `poissonSfPropagate` (arrays and correlation) | `n`: the number of events you counted; `mu`: the expected number of events | The probability of `n` events or more, from 0 to 1 |
| `poissonSfI64` | not in this package | none | none |
| `poissonSfRatio` | not in this package | none | none |
| `sidakPGlobal` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `sidakPGlobalPropagate` (arrays and correlation) | `p_local`: the local p-value; `trials`: the number of independent trials | The global p-value, from 0 to 1 |
| `sidakPGlobalI64` | not in this package | none | none |
| `sidakPGlobalRatio` | not in this package | none | none |
| `trialsFactor` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `trialsFactorPropagate` (arrays and correlation) | `q`: the test statistic of the peak; `n_ref`: the expected number of up-crossings at the level `q_ref`; `q_ref`: the reference level | The ratio of the global p-value to the local p-value |
| `trialsFactorI64` | not in this package | none | none |
| `trialsFactorRatio` | not in this package | none | none |
| `upperLimit` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `upperLimitPropagate` (arrays and correlation) | `n`: the number of events you counted; `cl`: the confidence level, as a fraction (0.9 means 90 percent) | The upper limit of the mean, as an expected count |
| `upperLimitI64` | not in this package | none | none |
| `upperLimitRatio` | not in this package | none | none |
| `version` | `Double` form | none | text |
| `wstat` | `Double` form, `Float` form | `on_counts`: the counts in the signal region; `off_counts`: the counts in the control region; `tau`: the control exposure divided by the signal exposure; `model_signal`: the expected signal per bin | A number, 0 or more |
| `zFromP` | `Double` form, `Float` form, `Measured` form (result with `stdDev` and notes), `zFromPPropagate` (arrays and correlation) | `p`: the p-value (a probability) | The significance `z`, in standard deviations |
| `zFromPI64` | not in this package | none | none |
| `zFromPRatio` | not in this package | none | none |

## Functions

### version

```kotlin
version(): String
```

**In plain words:** Return the C library version.

### errorKind

```kotlin
errorKind(code: Int): ErrorKind
```

**In plain words:** Classify a native error detail code.

### errorKindName

```kotlin
errorKindName(code: Int): String
```

**In plain words:** Name a native error category.

### asimovDiscoveryZ

```kotlin
asimovDiscoveryZ(s: Double, b: Double): Double
asimovDiscoveryZ(s: Float, b: Float): Float
asimovDiscoveryZ(s: Measured, b: Measured): UncertainResult
asimovDiscoveryZPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### asimovDiscoveryZUnc

```kotlin
asimovDiscoveryZUnc(s: Double, b: Double, sigmaB: Double): Double
asimovDiscoveryZUnc(s: Float, b: Float, sigmaB: Float): Float
asimovDiscoveryZUnc(s: Measured, b: Measured, sigmaB: Measured): UncertainResult
asimovDiscoveryZUncPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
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

```kotlin
asimovExclusionZ(s: Double, b: Double): Double
asimovExclusionZ(s: Float, b: Float): Float
asimovExclusionZ(s: Measured, b: Measured): UncertainResult
asimovExclusionZPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### normalSf

```kotlin
normalSf(z: Double): Double
normalSf(z: Float): Float
normalSf(z: Measured): UncertainResult
normalSfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the complementary error function, so small tails stay exact.

### normalCdf

```kotlin
normalCdf(z: Double): Double
normalCdf(z: Float): Float
normalCdf(z: Measured): UncertainResult
normalCdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the error function.

### zFromP

```kotlin
zFromP(p: Double): Double
zFromP(p: Float): Float
zFromP(p: Measured): UncertainResult
zFromPPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### pValueFromQ

```kotlin
pValueFromQ(q: Double): PValueZ
pValueFromQ(q: Float): PValueZF32
pValueFromQ(q: Measured): List<UncertainOutput>
pValueFromQPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput>
```

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### pValueQTilde

```kotlin
pValueQTilde(q: Double, muOverSigma: Double): PValueZ
pValueQTilde(q: Float, muOverSigma: Float): PValueZF32
pValueQTilde(q: Measured, muOverSigma: Measured): List<UncertainOutput>
pValueQTildePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput>
```

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the asymptotic formula with a boundary at zero signal.

### clsFromQ

```kotlin
clsFromQ(q: Double, qAsimov: Double): Double
clsFromQ(q: Float, qAsimov: Float): Float
clsFromQ(q: Measured, qAsimov: Measured): UncertainResult
clsFromQPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

### expectedClsLimit

```kotlin
expectedClsLimit(sigma: Double, cl: Double, nSigma: Double): Double
expectedClsLimit(sigma: Float, cl: Float, nSigma: Float): Float
expectedClsLimit(sigma: Measured, cl: Measured, nSigma: Measured): UncertainResult
expectedClsLimitPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).

**Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### grossVitellsPGlobal

```kotlin
grossVitellsPGlobal(q: Double, nRef: Double, qRef: Double): Double
grossVitellsPGlobal(q: Float, nRef: Float, qRef: Float): Float
grossVitellsPGlobal(q: Measured, nRef: Measured, qRef: Measured): UncertainResult
grossVitellsPGlobalPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### trialsFactor

```kotlin
trialsFactor(q: Double, nRef: Double, qRef: Double): Double
trialsFactor(q: Float, nRef: Float, qRef: Float): Float
trialsFactor(q: Measured, nRef: Measured, qRef: Measured): UncertainResult
trialsFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the local p-value is too small for the type (`Error::NoValue`).

**Method:** It divides `gross_vitells_p_global` by the local p-value.

### sidakPGlobal

```kotlin
sidakPGlobal(pLocal: Double, trials: Double): Double
sidakPGlobal(pLocal: Float, trials: Float): Float
sidakPGlobal(pLocal: Measured, trials: Measured): UncertainResult
sidakPGlobalPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### liMaZ

```kotlin
liMaZ(nOn: Int, nOff: Int, alpha: Double): Double
liMaZ(nOn: Int, nOff: Int, alpha: Float): Float
liMaZ(nOn: Int, nOff: Int, alpha: Measured): UncertainResult
liMaZPropagate(nOn: Int, nOff: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio (equation 17 of Li and Ma).

### onoffProfileB

```kotlin
onoffProfileB(nOn: Int, nOff: Int, tau: Double, s: Double): Double
onoffProfileB(nOn: Int, nOff: Int, tau: Float, s: Float): Float
onoffProfileB(nOn: Int, nOff: Int, tau: Measured, s: Measured): UncertainResult
onoffProfileBPropagate(nOn: Int, nOff: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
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

```kotlin
onoffQ(nOn: Int, nOff: Int, tau: Double, s: Double): Double
onoffQ(nOn: Int, nOff: Int, tau: Float, s: Float): Float
onoffQ(nOn: Int, nOff: Int, tau: Measured, s: Measured): UncertainResult
onoffQPropagate(nOn: Int, nOff: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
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

### poissonPmf

```kotlin
poissonPmf(n: Int, mu: Double): Double
poissonPmf(n: Int, mu: Float): Float
poissonPmf(n: Int, mu: Measured): UncertainResult
poissonPmfPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It works in logarithms, so large counts do not overflow.

### poissonCdf

```kotlin
poissonCdf(n: Int, mu: Double): Double
poissonCdf(n: Int, mu: Float): Float
poissonCdf(n: Int, mu: Measured): UncertainResult
poissonCdfPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### poissonSf

```kotlin
poissonSf(n: Int, mu: Double): Double
poissonSf(n: Int, mu: Float): Float
poissonSf(n: Int, mu: Measured): UncertainResult
poissonSfPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

### clsValues

```kotlin
clsValues(n: Int, s: Double, b: Double): ClsValues
clsValues(n: Int, s: Float, b: Float): ClsValuesF32
clsValues(n: Int, s: Measured, b: Measured): List<UncertainOutput>
clsValuesPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput>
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

### clsUpperLimit

```kotlin
clsUpperLimit(n: Int, b: Double, cl: Double): Double
clsUpperLimit(n: Int, b: Float, cl: Float): Float
clsUpperLimit(n: Int, b: Measured, cl: Measured): UncertainResult
clsUpperLimitPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the signal, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the search for the root fails (`Error::NoValue`).

**Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### clsExpectedLimits

```kotlin
clsExpectedLimits(b: Double, cl: Double): ExpectedLimits
clsExpectedLimits(b: Float, cl: Float): ExpectedLimitsF32
clsExpectedLimits(b: Measured, cl: Measured): List<UncertainOutput>
clsExpectedLimitsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput>
```

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### discoveryPValue

```kotlin
discoveryPValue(n: Int, b: Double): PValueZ
discoveryPValue(n: Int, b: Float): PValueZF32
discoveryPValue(n: Int, b: Measured): List<UncertainOutput>
discoveryPValuePropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput>
```

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### lrDiscoveryZ

```kotlin
lrDiscoveryZ(n: Int, b: Double): Double
lrDiscoveryZ(n: Int, b: Float): Float
lrDiscoveryZ(n: Int, b: Measured): UncertainResult
lrDiscoveryZPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio test statistic.

### discoveryCount

```kotlin
discoveryCount(b: Double, z: Double): Int
discoveryCount(b: Float, z: Float): Int
```

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### fcAcceptance

```kotlin
fcAcceptance(mu: Double, b: Double, cl: Double): CountInterval
fcAcceptance(mu: Float, b: Float, cl: Float): CountInterval
```

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

**Inputs:**
- `mu`: the signal mean you test. An expected count (no unit). A finite number from 0 to 10,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of whole counts. Counts between them are accepted.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`). The sum `mu + b` must also be at most 10,000,000.

**Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### fcInterval

```kotlin
fcInterval(n: Int, b: Double, cl: Double, step: Double, muMax: Double): Interval
fcInterval(n: Int, b: Float, cl: Float, step: Float, muMax: Float): IntervalF32
fcInterval(n: Int, b: Measured, cl: Measured, step: Measured, muMax: Measured): List<UncertainOutput>
fcIntervalPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput>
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

### countRatioInterval

```kotlin
countRatioInterval(a: Int, b: Int, exposureA: Double, exposureB: Double, cl: Double, method: Int = 0, priorA: Double = 0.5, priorB: Double = 0.5): Interval
countRatioInterval(a: Int, b: Int, exposureA: Float, exposureB: Float, cl: Float, method: Int = 0, priorA: Float = 0.5f, priorB: Float = 0.5f): IntervalF32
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

### hardnessRatioInterval

```kotlin
hardnessRatioInterval(hard: Int, soft: Int, exposureHard: Double, exposureSoft: Double, cl: Double, method: Int = 0, priorA: Double = 0.5, priorB: Double = 0.5): Interval
hardnessRatioInterval(hard: Int, soft: Int, exposureHard: Float, exposureSoft: Float, cl: Float, method: Int = 0, priorA: Float = 0.5f, priorB: Float = 0.5f): IntervalF32
```

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` above.
- `exposure_hard`, `exposure_soft`, `cl`, `method`: as above.

**Result:** `[low, high]`, two numbers from -1 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It maps the limits `r` of the rate ratio to `(r - 1) / (r + 1)`. For equal exposure this is `2 p - 1` of the limits of the fraction. A missing upper limit of `r` gives the upper limit 1.

### upperLimit

```kotlin
upperLimit(n: Int, cl: Double): Double
upperLimit(n: Int, cl: Float): Float
upperLimit(n: Int, cl: Measured): UncertainResult
upperLimitPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

### lowerLimit

```kotlin
lowerLimit(n: Int, cl: Double): Double
lowerLimit(n: Int, cl: Float): Float
lowerLimit(n: Int, cl: Measured): UncertainResult
lowerLimitPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult
```

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

### centralInterval

```kotlin
centralInterval(n: Int, cl: Double): Interval
centralInterval(n: Int, cl: Float): IntervalF32
centralInterval(n: Int, cl: Measured): List<UncertainOutput>
centralIntervalPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput>
```

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It puts half of the missing probability in each tail.

### betaCdf

```kotlin
betaCdf(x: Double, a: Double, b: Double): Double
betaCdf(x: Float, a: Float, b: Float): Float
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

```kotlin
betaQuantile(p: Double, a: Double, b: Double): Double
betaQuantile(p: Float, a: Float, b: Float): Float
```

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:**
- `p`: a probability, above 0 and below 1.
- `a`: the first shape, above 0, at most 2,000,000.
- `b`: the second shape, above 0, at most 2,000,000.

**Result:** The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is below the smallest normal number (`Error::NoValue`).

**Method:** It halves the range 0 to 1 until no float lies between the ends.

### fractionIntervalBayes

```kotlin
fractionIntervalBayes(k: Int, n: Int, cl: Double, priorA: Double, priorB: Double): Interval
fractionIntervalBayes(k: Int, n: Int, cl: Float, priorA: Float, priorB: Float): IntervalF32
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

### fractionMedianBayes

```kotlin
fractionMedianBayes(k: Int, n: Int, priorA: Double, priorB: Double): Double
fractionMedianBayes(k: Int, n: Int, priorA: Float, priorB: Float): Float
```

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. There is no default.

**Result:** The median, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the quantile has no value (`Error::NoValue`).

**Method:** It is the quantile at 1/2 of the posterior of [fraction_interval_bayes](#fraction_interval_bayes).

### fractionIntervalExact

```kotlin
fractionIntervalExact(k: Int, n: Int, cl: Double): Interval
fractionIntervalExact(k: Int, n: Int, cl: Float): IntervalF32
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

```kotlin
fractionIntervalWilson(k: Int, n: Int, cl: Double): Interval
fractionIntervalWilson(k: Int, n: Int, cl: Float): IntervalF32
```

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves `(k/n - p)^2 = z^2 p (1-p) / n` for `p`, with `z = z_from_p(alpha/2)`, and finds the second root without a subtraction.

### cash

```kotlin
cash(counts: IntArray, model: DoubleArray): Double
cash(counts: IntArray, model: FloatArray): Float
```

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** `C = 2 sum (m - n ln m)`, no unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).

**Method:** It sums the Poisson log-likelihood terms that depend on the model.

### cstat

```kotlin
cstat(counts: IntArray, model: DoubleArray): Double
cstat(counts: IntArray, model: FloatArray): Float
```

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:**
- `counts`: the observed counts per bin. A slice of whole numbers, each 0 to 1,000,000, at least 1 bin.
- `model`: the expected count per bin. A slice of the same length, each 0 to 10,000,000.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has `m = 0` with `n` above 0 (`Error::NoValue`).

**Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.

### cstatExpected

```kotlin
cstatExpected(model: DoubleArray): Interval
cstatExpected(model: FloatArray): IntervalF32
```

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:**
- `model`: the expected counts. A slice, at least 1, each above 0 and at most 900,000. The values are taken as known, not fitted.

**Result:** `[mean, variance]`, two numbers.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It sums the exact Poisson terms for counts within 12 standard deviations of each mean, plus 40.

### wstat

```kotlin
wstat(onCounts: IntArray, offCounts: IntArray, modelSignal: DoubleArray, tau: Double): Double
wstat(onCounts: IntArray, offCounts: IntArray, modelSignal: FloatArray, tau: Float): Float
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

### onoffPBi

```kotlin
onoffPBi(nOn: Int, nOff: Int, tau: Double): Double
onoffPBi(nOn: Int, nOff: Int, tau: Float): Float
```

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the p-value in 0 to 1. For `n_on = 0` it is 1.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or the incomplete beta function has no value (`Error::NoValue`).

**Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

### onoffZBi

```kotlin
onoffZBi(nOn: Int, nOff: Int, tau: Double): Double
onoffZBi(nOn: Int, nOff: Int, tau: Float): Float
```

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 1 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the significance in standard deviations. It is negative when the p-value is above 1/2.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`Error::NoValue`).

**Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

### fcGaussAcceptance

```kotlin
fcGaussAcceptance(m: Double, cl: Double): Interval
fcGaussAcceptance(m: Float, cl: Float): IntervalF32
```

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

**It fails when:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).

**Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### fcGaussInterval

```kotlin
fcGaussInterval(x: Double, cl: Double): Interval
fcGaussInterval(x: Float, cl: Float): IntervalF32
```

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

**It fails when:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).

**Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### fcGaussIntervalSigma

```kotlin
fcGaussIntervalSigma(x: Double, sigma: Double, cl: Double): Interval
fcGaussIntervalSigma(x: Float, sigma: Float, cl: Float): IntervalF32
```

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_sigma_u, fc_gauss_interval_u, fraction_interval_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, fraction_median_bayes_u, onoff_p_bi_u, onoff_z_bi_u, batch_kernel, onoff_profile_b_batch

<!-- generated: functions end -->

## Release notes

No release yet. If the registry does not have this version, build it from the source folder as shown above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

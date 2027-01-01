# ricemath-phys-stats for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.


Java 22 or later calls the same native statistics library through the Foreign Function and Memory API.
There is no JNI code and no third-party Java dependency.

## Install

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-phys-stats</artifactId>
  <version>0.1.2</version>
</dependency>
```

For Gradle:

```groovy
repositories { mavenCentral() }
dependencies { implementation 'com.ricemath:ricemath-phys-stats:0.1.2' }
```

If the registry does not have this version, build it from the source. Use a copy of this repository (Java 22 or later):

```sh
cargo build --release -p ricemath-phys-stats-capi
mkdir -p target/java/classes
javac --release 22 -d target/java/classes $(find java/src/main/java -name '*.java')
jar --create --file target/java/ricemath-phys-stats.jar -C target/java/classes .
```

Put the jar on your class path. Set the system property `ricemath.phys-stats.lib` to the full path of the C library that `cargo build` made in `target/release/` (see below).

Enable native access when running your application:

```sh
java --enable-native-access=ALL-UNNAMED -cp 'your-classpath' Example
```

The jar includes the C shared library for these platforms. No separate native installation is needed:

| Operating system | CPU architectures | Resource directories |
| --- | --- | --- |
| Linux (glibc) | x86_64, aarch64 | `native/linux-x86_64`, `native/linux-aarch64` |
| macOS | x86_64, aarch64 | `native/macos-x86_64`, `native/macos-aarch64` |
| Windows | x86_64 | `native/windows-x86_64` |

Java's `amd64` and `arm64` architecture names map to `x86_64` and `aarch64`.
Windows ARM64 is not included in the current C release matrix.
The library must match the operating system and architecture of the JDK.
The loader extracts the resource into a private process temporary directory, unloads it and
removes the directory when Java exits normally. Abrupt termination can leave temporary files.

The loader checks these sources in order:

1. The property `ricemath.phys-stats.lib`, as an absolute or relative file path.
2. The environment variable `RICEMATH_PHYS_STATS_LIB`, as a file path.
3. A jar resource `native/<os>-<arch>/<filename>` (then a legacy root resource).
4. The system library path (`java.library.path`).

An invalid explicit path fails immediately. If loading fails, the error names the platform,
expected file and `ricemath.phys-stats.lib` property. To use a separately built library:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.phys-stats.lib=/absolute/path/libricemath_phys_stats_capi.so \
  -cp target/java/ricemath-phys-stats.jar:target/java/example Example
```

On macOS use `libricemath_phys_stats_capi.dylib`; on Windows use
`ricemath_phys_stats_capi.dll` and `;` between class path entries.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.physstats.PhysStats;
import com.ricemath.physstats.PhysStatsException;

/** Example of probabilities and recoverable errors. */
public final class Example {
    private Example() {}

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        System.out.println("Normal upper tail at zero = " + PhysStats.normalSf(0.0));
        var result = PhysStats.discoveryPValue(10, 3.2);
        System.out.printf(java.util.Locale.ROOT, "p = %.6e%nZ = %.4f%n", result.p(), result.z());
        var wilson = PhysStats.fractionIntervalWilson(3, 10, 0.9);
        System.out.printf(java.util.Locale.ROOT, "Wilson interval = %.4f to %.4f%n", wilson.lower(), wilson.upper());
        double cash = PhysStats.cash(new int[] {3, 0, 12, 5}, new double[] {2.5, 1.25, 9.0, 6.5});
        System.out.printf(java.util.Locale.ROOT, "Cash = %.4f%n", cash);
        try {
            PhysStats.zFromP(-1.0);
        } catch (PhysStatsException error) {
            System.out.println(error.kind() + ": " + error.detail().field());
        }
    }
}
```

Compile with:

```sh
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-phys-stats.jar -d target/java/example java/examples/Example.java
```

Run with the command above. It prints:

```output
Normal upper tail at zero = 0.5
p = 1.761888e-03
Z = 2.9179
Wilson interval = 0.1269 to 0.5583
Cash = -38.4492
INVALID_INPUT: p
```

## Errors

Every numerical method either returns a value or throws `PhysStatsException`, an unchecked exception.
The exception has `kind()` and `detail()`. The example catches an invalid p-value and prints its kind and field.
`getMessage()` includes the kind and all detail fields. No numerical call returns a status code.

`Kind` contains `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.
`Detail` contains `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`,
`field` and `reason`. These are copied Java values and survive later calls.
`set` uses bits 1, 2, 4, 8 and 16 for the five numeric fields, in that order.
Unsigned 64-bit fields use the bits of a Java `long`; use `Long.toUnsignedString` to display them.

## Types, units and threads

Use `double` inputs for f64. Use `float` inputs, such as `3.2f`, for the f32 overload.
Counts use `int` and are restricted to 0 through 1,000,000. Negative Java counts are rejected by C.
Means are expected event counts, limited to 10,000,000 where the individual function says so.
Probabilities and ratios have no units. Significances are Gaussian standard deviations.
Input names below follow the mathematical notation; Java changes underscores to camel case,
for example `sigma_b` becomes `sigmaB` and `mu_max` becomes `muMax`.

Scalar results use `double`, `float` or `int`.
Multiple results use immutable records: `PValueZ(p, z)`, `Interval(lower, upper)`,
`CountInterval(lower, upper)`, `ClsValues(clsb, clb, cls)` and
`ExpectedLimits(minusTwoSigma, minusOneSigma, median, plusOneSigma, plusTwoSigma)`.
The f32 records have the suffix `F32`, except `CountInterval`, which always holds integers.
Each numerical call uses its own confined arena. No native memory remains after that call.
Methods can be called by multiple threads wherever the C function permits it.

No C functions are excluded. A C pointer with a length is a Java array; the header has no callback functions.
The Rust-only batch functions are not part of the C ABI.
Not in this language: onoff_profile_b_batch, batch_kernel

## Functions

### normalSf

```java
double normalSf(double z)
float normalSf(float z)
```

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the complementary error function, so small tails stay exact.

### normalCdf

```java
double normalCdf(double z)
float normalCdf(float z)
```

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the error function.

### zFromP

```java
double zFromP(double p)
float zFromP(float p)
```

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### poissonPmf

```java
double poissonPmf(int n, double mu)
float poissonPmf(int n, float mu)
```

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It works in logarithms, so large counts do not overflow.

### poissonCdf

```java
double poissonCdf(int n, double mu)
float poissonCdf(int n, float mu)
```

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### poissonSf

```java
double poissonSf(int n, double mu)
float poissonSf(int n, float mu)
```

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

### upperLimit

```java
double upperLimit(int n, double cl)
float upperLimit(int n, float cl)
```

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

### lowerLimit

```java
double lowerLimit(int n, double cl)
float lowerLimit(int n, float cl)
```

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

### centralInterval

```java
Interval centralInterval(int n, double cl)
IntervalF32 centralInterval(int n, float cl)
```

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It puts half of the missing probability in each tail.

### betaCdf

```java
double betaCdf(double x, double a, double b)
float betaCdf(float x, float a, float b)
```

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:**
- `x`: the point, 0 to 1.
- `a`, `b`: the two shapes. Finite numbers above 0.

**Result:** A probability, 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

### betaQuantile

```java
double betaQuantile(double p, double a, double b)
float betaQuantile(float p, float a, float b)
```

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:**
- `p`: the probability, 0 to 1.
- `a`, `b`: the two shapes. Finite numbers above 0.

**Result:** A point from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

### fractionIntervalBayes

```java
Interval fractionIntervalBayes(int k, int n, double cl, double priorA, double priorB)
IntervalF32 fractionIntervalBayes(int k, int n, float cl, float priorA, float priorB)
```

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 0 to 1,000,000.
- `cl`: the credible level, as a fraction. A number above 0 and below 1.
- `priorA`, `priorB`: the shapes of the beta prior. Numbers above 0.

**Result:** A pair `lower`, `upper` of fractions, 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

### fractionMedianBayes

```java
double fractionMedianBayes(int k, int n, double priorA, double priorB)
float fractionMedianBayes(int k, int n, float priorA, float priorB)
```

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:**
- `k`, `n`: the successes and the trials, as for `fractionIntervalBayes`.
- `priorA`, `priorB`: the shapes of the beta prior. Numbers above 0.

**Result:** A fraction, 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

### fractionIntervalExact

```java
Interval fractionIntervalExact(int k, int n, double cl)
IntervalF32 fractionIntervalExact(int k, int n, float cl)
```

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:**
- `k`, `n`: the successes and the trials, as for `fractionIntervalBayes`.
- `cl`: the confidence level, as a fraction. A number above 0 and below 1.

**Result:** A pair `lower`, `upper` of fractions, 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

### fractionIntervalWilson

```java
Interval fractionIntervalWilson(int k, int n, double cl)
IntervalF32 fractionIntervalWilson(int k, int n, float cl)
```

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:**
- `k`, `n`: the successes and the trials, as for `fractionIntervalBayes`.
- `cl`: the confidence level, as a fraction. A number above 0 and below 1.

**Result:** A pair `lower`, `upper` of fractions, 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

### cash

```java
double cash(int[] counts, double[] model)
float cash(int[] counts, float[] model)
```

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:**
- `counts`: the counts of the bins. Whole numbers, 0 to 1,000,000.
- `model`: the expected counts of the bins. Numbers above 0, as many as `counts`.

**Result:** The Cash statistic.

**It fails when:** an input is outside its allowed range (`PhysStatsException`), or the arrays have different lengths (`IllegalArgumentException`).

### cstat

```java
double cstat(int[] counts, double[] model)
float cstat(int[] counts, float[] model)
```

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:** as for `cash`.

**Result:** The C statistic.

**It fails when:** as for `cash`.

### cstatExpected

```java
Interval cstatExpected(double[] model)
IntervalF32 cstatExpected(float[] model)
```

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:**
- `model`: the expected counts of the bins. Numbers above 0, at most 900,000.

**Result:** `lower` is the mean and `upper` is the variance.

**It fails when:** an input is outside its allowed range (`Error::InvalidInput`).

### wstat

```java
double wstat(int[] onCounts, int[] offCounts, double[] modelSignal, double tau)
float wstat(int[] onCounts, int[] offCounts, float[] modelSignal, float tau)
```

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:**
- `onCounts`, `offCounts`: the counts in the on and off regions. Whole numbers, as many in each.
- `modelSignal`: the expected signal of the bins, as many as the counts.
- `tau`: the off exposure divided by the on exposure. A number above 0.

**Result:** The W statistic.

**It fails when:** an input is outside its allowed range (`PhysStatsException`), or the arrays have different lengths (`IllegalArgumentException`).

### asimovDiscoveryZ

```java
double asimovDiscoveryZ(double s, double b)
float asimovDiscoveryZ(float s, float b)
```

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### asimovDiscoveryZUnc

```java
double asimovDiscoveryZUnc(double s, double b, double sigmaB)
float asimovDiscoveryZUnc(float s, float b, float sigmaB)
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

```java
double asimovExclusionZ(double s, double b)
float asimovExclusionZ(float s, float b)
```

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### discoveryPValue

```java
PValueZ discoveryPValue(int n, double b)
PValueZF32 discoveryPValue(int n, float b)
```

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### lrDiscoveryZ

```java
double lrDiscoveryZ(int n, double b)
float lrDiscoveryZ(int n, float b)
```

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio test statistic.

### discoveryCount

```java
int discoveryCount(double b, double z)
int discoveryCount(float b, float z)
```

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### clsValues

```java
ClsValues clsValues(int n, double s, double b)
ClsValuesF32 clsValues(int n, float s, float b)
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

```java
double clsUpperLimit(int n, double b, double cl)
float clsUpperLimit(int n, float b, float cl)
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

```java
ExpectedLimits clsExpectedLimits(double b, double cl)
ExpectedLimitsF32 clsExpectedLimits(float b, float cl)
```

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### fcAcceptance

```java
CountInterval fcAcceptance(double mu, double b, double cl)
CountInterval fcAcceptance(float mu, float b, float cl)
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

```java
Interval fcInterval(int n, double b, double cl, double step, double muMax)
IntervalF32 fcInterval(int n, float b, float cl, float step, float muMax)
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

```java
Interval countRatioInterval(int a, int b, double exposureA, double exposureB, double cl, int method, double priorA, double priorB)
IntervalF32 countRatioInterval(int a, int b, float exposureA, float exposureB, float cl, int method, float priorA, float priorB)
```

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Inputs:**
- `a`, `b`: counts, whole numbers.
- `exposureA`, `exposureB`: exposures, finite numbers above 0.
- `cl`: the confidence level, a finite number above 0 and below 1.
- `method`: 0 exact, 1 wilson, 2 bayes.
- `priorA`, `priorB`: priors, used with method 2.

**Result:** An `Interval` of `[low, high]`.

**It fails when:** an input is out of range. The upper limit may not exist. Then `countRatioInterval` throws, because its `Interval` has no empty form. To read an absent limit as a value, call `RatioLimits.count(a, b, exposureA, exposureB, cl, method, priorA, priorB)`. It gives `Limits(low, high, kind)`. `high` is an empty `OptionalDouble`, never 0, and `kind` is `"absent_limit"`. When both limits exist, `kind` is `"ok"`.

### hardnessRatioInterval

```java
Interval hardnessRatioInterval(int hard, int soft, double exposureHard, double exposureSoft, double cl, int method, double priorA, double priorB)
IntervalF32 hardnessRatioInterval(int hard, int soft, float exposureHard, float exposureSoft, float cl, int method, float priorA, float priorB)
```

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:**
- `hard`, `soft`: counts, whole numbers.
- `exposureHard`, `exposureSoft`: exposures, finite numbers above 0.
- `cl`: the confidence level, a finite number above 0 and below 1.
- `method`: 0 exact, 1 wilson, 2 bayes.
- `priorA`, `priorB`: priors, used with method 2.

**Result:** An `Interval` of `[low, high]`.

**It fails when:** an input is out of range (no limit is absent for the hardness ratio). `RatioLimits.hardness(hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB)` gives the same `Limits` form with `kind` `"ok"`.

### pValueFromQ

```java
PValueZ pValueFromQ(double q)
PValueZF32 pValueFromQ(float q)
```

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### pValueQTilde

```java
PValueZ pValueQTilde(double q, double muOverSigma)
PValueZF32 pValueQTilde(float q, float muOverSigma)
```

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the asymptotic formula with a boundary at zero signal.

### clsFromQ

```java
double clsFromQ(double q, double qAsimov)
float clsFromQ(float q, float qAsimov)
```

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

### expectedClsLimit

```java
double expectedClsLimit(double sigma, double cl, double nSigma)
float expectedClsLimit(float sigma, float cl, float nSigma)
```

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).

**Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### liMaZ

```java
double liMaZ(int nOn, int nOff, double alpha)
float liMaZ(int nOn, int nOff, float alpha)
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

```java
double onoffProfileB(int nOn, int nOff, double tau, double s)
float onoffProfileB(int nOn, int nOff, float tau, float s)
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

```java
double onoffQ(int nOn, int nOff, double tau, double s)
float onoffQ(int nOn, int nOff, float tau, float s)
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

### grossVitellsPGlobal

```java
double grossVitellsPGlobal(double q, double nRef, double qRef)
float grossVitellsPGlobal(float q, float nRef, float qRef)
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

```java
double trialsFactor(double q, double nRef, double qRef)
float trialsFactor(float q, float nRef, float qRef)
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

```java
double sidakPGlobal(double pLocal, double trials)
float sidakPGlobal(float pLocal, float trials)
```

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### version

`String version()` returns the loaded C library version. It takes no arguments.

### errorKind

`PhysStatsException.Kind errorKind(int code)` returns the category of a native detail code.
It takes the complete code stored in an exception detail. It has no units.

### errorKindName

`String errorKindName(int code)` returns the C category name of a native detail code.
It takes the complete code stored in an exception detail. It has no units.

### onoffPBi

```java
double onoffPBi(int nOn, int nOff, double tau)
float onoffPBi(int nOn, int nOff, float tau)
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

```java
double onoffZBi(int nOn, int nOff, double tau)
float onoffZBi(int nOn, int nOff, float tau)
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

```java
Interval fcGaussAcceptance(double m, double cl)
IntervalF32 fcGaussAcceptance(float m, float cl)
```

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

**It fails when:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).

**Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### fcGaussInterval

```java
Interval fcGaussInterval(double x, double cl)
IntervalF32 fcGaussInterval(float x, float cl)
```

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

**It fails when:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).

**Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### fcGaussIntervalSigma

```java
Interval fcGaussIntervalSigma(double x, double sigma, double cl)
IntervalF32 fcGaussIntervalSigma(float x, float sigma, float cl)
```

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

## Plain and measured calls side by side

Plain calls do not change. Every `double` and `float` call above compiles without a cast,
returns the same bits and throws the same exceptions as before. The measured overloads are an
addition: pass `Measured` values when your inputs have a standard deviation. A `Measured.exact(x)`
input has zero standard deviation, so its `value()` equals the plain result.

```java
double plain = PhysStats.normalSf(0.5);
UncertainResult measured = PhysStats.normalSf(new Measured(0.5, 0.1));
double same = PhysStats.normalSf(Measured.exact(0.5)).value(); // same bits as plain

double limit = PhysStats.upperLimit(4, 0.9);
UncertainResult limitMeasured = PhysStats.upperLimit(4, new Measured(0.9, 0.01));
```

## Uncertainty propagation

Each in-scope function has a same-name overload that takes one `Measured` per real input in plain order, and a lower-level method that ends in `Propagate`. Integer counts stay plain `int` arguments and come first. The `Propagate` method takes `double[] values`, `double[] stdDevs` and a `double[][] correlation` (null means independent inputs). The C library does the maths. A one-output function returns `UncertainResult`; other functions return `List<UncertainOutput>`. Units do not change. A temperature input has its uncertainty written as a temperature difference. A `near_limit` result carries a warning that names the input, and one `System.Logger` WARNING is written for each such input. An output lost at a jump is unavailable with its reason; if no output is left, the call throws `PhysStatsException` with kind `UNAVAILABLE`. A bad standard deviation gives `BAD_STD_DEV`, a bad correlation matrix gives `BAD_CORRELATION`, and an out-of-range nominal value gives `INVALID_INPUT`.

### asimovDiscoveryZPropagate

```java
UncertainResult-or-List<UncertainOutput> asimovDiscoveryZ(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> asimovDiscoveryZPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `asimovDiscoveryZ`. See `asimovDiscoveryZ` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### asimovDiscoveryZUncPropagate

```java
UncertainResult-or-List<UncertainOutput> asimovDiscoveryZUnc(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> asimovDiscoveryZUncPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `asimovDiscoveryZUnc`. See `asimovDiscoveryZUnc` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### asimovExclusionZPropagate

```java
UncertainResult-or-List<UncertainOutput> asimovExclusionZ(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> asimovExclusionZPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `asimovExclusionZ`. See `asimovExclusionZ` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### normalSfPropagate

```java
UncertainResult-or-List<UncertainOutput> normalSf(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> normalSfPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `normalSf`. See `normalSf` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### normalCdfPropagate

```java
UncertainResult-or-List<UncertainOutput> normalCdf(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> normalCdfPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `normalCdf`. See `normalCdf` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### zFromPPropagate

```java
UncertainResult-or-List<UncertainOutput> zFromP(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> zFromPPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `zFromP`. See `zFromP` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### clsFromQPropagate

```java
UncertainResult-or-List<UncertainOutput> clsFromQ(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> clsFromQPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `clsFromQ`. See `clsFromQ` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### expectedClsLimitPropagate

```java
UncertainResult-or-List<UncertainOutput> expectedClsLimit(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> expectedClsLimitPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `expectedClsLimit`. See `expectedClsLimit` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### grossVitellsPGlobalPropagate

```java
UncertainResult-or-List<UncertainOutput> grossVitellsPGlobal(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> grossVitellsPGlobalPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `grossVitellsPGlobal`. See `grossVitellsPGlobal` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### trialsFactorPropagate

```java
UncertainResult-or-List<UncertainOutput> trialsFactor(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> trialsFactorPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `trialsFactor`. See `trialsFactor` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### sidakPGlobalPropagate

```java
UncertainResult-or-List<UncertainOutput> sidakPGlobal(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> sidakPGlobalPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `sidakPGlobal`. See `sidakPGlobal` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### liMaZPropagate

```java
UncertainResult-or-List<UncertainOutput> liMaZ(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> liMaZPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `liMaZ`. See `liMaZ` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### onoffProfileBPropagate

```java
UncertainResult-or-List<UncertainOutput> onoffProfileB(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> onoffProfileBPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `onoffProfileB`. See `onoffProfileB` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### onoffQPropagate

```java
UncertainResult-or-List<UncertainOutput> onoffQ(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> onoffQPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `onoffQ`. See `onoffQ` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### poissonPmfPropagate

```java
UncertainResult-or-List<UncertainOutput> poissonPmf(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> poissonPmfPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `poissonPmf`. See `poissonPmf` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### poissonCdfPropagate

```java
UncertainResult-or-List<UncertainOutput> poissonCdf(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> poissonCdfPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `poissonCdf`. See `poissonCdf` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### poissonSfPropagate

```java
UncertainResult-or-List<UncertainOutput> poissonSf(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> poissonSfPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `poissonSf`. See `poissonSf` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### clsUpperLimitPropagate

```java
UncertainResult-or-List<UncertainOutput> clsUpperLimit(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> clsUpperLimitPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `clsUpperLimit`. See `clsUpperLimit` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### lrDiscoveryZPropagate

```java
UncertainResult-or-List<UncertainOutput> lrDiscoveryZ(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> lrDiscoveryZPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `lrDiscoveryZ`. See `lrDiscoveryZ` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### upperLimitPropagate

```java
UncertainResult-or-List<UncertainOutput> upperLimit(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> upperLimitPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `upperLimit`. See `upperLimit` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### lowerLimitPropagate

```java
UncertainResult-or-List<UncertainOutput> lowerLimit(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> lowerLimitPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `lowerLimit`. See `lowerLimit` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### pValueFromQPropagate

```java
UncertainResult-or-List<UncertainOutput> pValueFromQ(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> pValueFromQPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `pValueFromQ`. See `pValueFromQ` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### pValueQTildePropagate

```java
UncertainResult-or-List<UncertainOutput> pValueQTilde(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> pValueQTildePropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `pValueQTilde`. See `pValueQTilde` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### discoveryPValuePropagate

```java
UncertainResult-or-List<UncertainOutput> discoveryPValue(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> discoveryPValuePropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `discoveryPValue`. See `discoveryPValue` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### fcIntervalPropagate

```java
UncertainResult-or-List<UncertainOutput> fcInterval(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> fcIntervalPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `fcInterval`. See `fcInterval` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### centralIntervalPropagate

```java
UncertainResult-or-List<UncertainOutput> centralInterval(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> centralIntervalPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `centralInterval`. See `centralInterval` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### clsValuesPropagate

```java
UncertainResult-or-List<UncertainOutput> clsValues(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> clsValuesPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `clsValues`. See `clsValues` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

### clsExpectedLimitsPropagate

```java
UncertainResult-or-List<UncertainOutput> clsExpectedLimits(..., Measured input, ...)
UncertainResult-or-List<UncertainOutput> clsExpectedLimitsPropagate(..., double[] values, double[] stdDevs, double[][] correlation)
```

Propagates the input uncertainty through `clsExpectedLimits`. See `clsExpectedLimits` for the inputs, domains and units. The array lengths must match the number of real inputs, or the call throws `IllegalArgumentException`.

## C function coverage

Each `_f32` name maps to the overload with `float` inputs. C `_ratio` and `_i64` forms
whose plain function exists are omitted: the forms of this language come with its own task.
This table lists the remaining header functions.

| C function | Java method |
|---|---|
| `rm_physstats_error_kind` | `errorKind` |
| `rm_physstats_error_kind_name` | `errorKindName` |
| `rm_physstats_version` | `version` |
| `rm_physstats_asimov_discovery_z` | `asimovDiscoveryZ` |
| `rm_physstats_asimov_discovery_z_f32` | `asimovDiscoveryZ` |
| `rm_physstats_asimov_discovery_z_unc` | `asimovDiscoveryZUnc` |
| `rm_physstats_asimov_discovery_z_unc_f32` | `asimovDiscoveryZUnc` |
| `rm_physstats_asimov_exclusion_z` | `asimovExclusionZ` |
| `rm_physstats_asimov_exclusion_z_f32` | `asimovExclusionZ` |
| `rm_physstats_normal_sf` | `normalSf` |
| `rm_physstats_normal_sf_f32` | `normalSf` |
| `rm_physstats_normal_cdf` | `normalCdf` |
| `rm_physstats_normal_cdf_f32` | `normalCdf` |
| `rm_physstats_z_from_p` | `zFromP` |
| `rm_physstats_z_from_p_f32` | `zFromP` |
| `rm_physstats_p_value_from_q` | `pValueFromQ` |
| `rm_physstats_p_value_from_q_f32` | `pValueFromQ` |
| `rm_physstats_p_value_q_tilde` | `pValueQTilde` |
| `rm_physstats_p_value_q_tilde_f32` | `pValueQTilde` |
| `rm_physstats_cls_from_q` | `clsFromQ` |
| `rm_physstats_cls_from_q_f32` | `clsFromQ` |
| `rm_physstats_expected_cls_limit` | `expectedClsLimit` |
| `rm_physstats_expected_cls_limit_f32` | `expectedClsLimit` |
| `rm_physstats_gross_vitells_p_global` | `grossVitellsPGlobal` |
| `rm_physstats_gross_vitells_p_global_f32` | `grossVitellsPGlobal` |
| `rm_physstats_trials_factor` | `trialsFactor` |
| `rm_physstats_trials_factor_f32` | `trialsFactor` |
| `rm_physstats_sidak_p_global` | `sidakPGlobal` |
| `rm_physstats_sidak_p_global_f32` | `sidakPGlobal` |
| `rm_physstats_li_ma_z` | `liMaZ` |
| `rm_physstats_li_ma_z_f32` | `liMaZ` |
| `rm_physstats_onoff_profile_b` | `onoffProfileB` |
| `rm_physstats_onoff_profile_b_f32` | `onoffProfileB` |
| `rm_physstats_onoff_q` | `onoffQ` |
| `rm_physstats_onoff_q_f32` | `onoffQ` |
| `rm_physstats_poisson_pmf` | `poissonPmf` |
| `rm_physstats_poisson_pmf_f32` | `poissonPmf` |
| `rm_physstats_poisson_cdf` | `poissonCdf` |
| `rm_physstats_poisson_cdf_f32` | `poissonCdf` |
| `rm_physstats_poisson_sf` | `poissonSf` |
| `rm_physstats_poisson_sf_f32` | `poissonSf` |
| `rm_physstats_cls_values` | `clsValues` |
| `rm_physstats_cls_values_f32` | `clsValues` |
| `rm_physstats_cls_upper_limit` | `clsUpperLimit` |
| `rm_physstats_cls_upper_limit_f32` | `clsUpperLimit` |
| `rm_physstats_cls_expected_limits` | `clsExpectedLimits` |
| `rm_physstats_cls_expected_limits_f32` | `clsExpectedLimits` |
| `rm_physstats_discovery_p_value` | `discoveryPValue` |
| `rm_physstats_discovery_p_value_f32` | `discoveryPValue` |
| `rm_physstats_lr_discovery_z` | `lrDiscoveryZ` |
| `rm_physstats_lr_discovery_z_f32` | `lrDiscoveryZ` |
| `rm_physstats_discovery_count` | `discoveryCount` |
| `rm_physstats_discovery_count_f32` | `discoveryCount` |
| `rm_physstats_fc_acceptance` | `fcAcceptance` |
| `rm_physstats_fc_acceptance_f32` | `fcAcceptance` |
| `rm_physstats_fc_interval` | `fcInterval` |
| `rm_physstats_fc_interval_f32` | `fcInterval` |
| `rm_physstats_count_ratio_interval` | `countRatioInterval` |
| `rm_physstats_count_ratio_interval_f32` | `countRatioInterval` |
| `rm_physstats_hardness_ratio_interval` | `hardnessRatioInterval` |
| `rm_physstats_hardness_ratio_interval_f32` | `hardnessRatioInterval` |
| `rm_physstats_upper_limit` | `upperLimit` |
| `rm_physstats_upper_limit_f32` | `upperLimit` |
| `rm_physstats_lower_limit` | `lowerLimit` |
| `rm_physstats_lower_limit_f32` | `lowerLimit` |
| `rm_physstats_central_interval` | `centralInterval` |
| `rm_physstats_central_interval_f32` | `centralInterval` |
| `rm_physstats_beta_cdf`, `rm_physstats_beta_cdf_f32` | `betaCdf` |
| `rm_physstats_beta_quantile`, `rm_physstats_beta_quantile_f32` | `betaQuantile` |
| `rm_physstats_fraction_interval_bayes`, `rm_physstats_fraction_interval_bayes_f32` | `fractionIntervalBayes` |
| `rm_physstats_fraction_median_bayes`, `rm_physstats_fraction_median_bayes_f32` | `fractionMedianBayes` |
| `rm_physstats_fraction_interval_exact`, `rm_physstats_fraction_interval_exact_f32` | `fractionIntervalExact` |
| `rm_physstats_fraction_interval_wilson`, `rm_physstats_fraction_interval_wilson_f32` | `fractionIntervalWilson` |
| `rm_physstats_cash`, `rm_physstats_cash_f32` | `cash` |
| `rm_physstats_cstat`, `rm_physstats_cstat_f32` | `cstat` |
| `rm_physstats_cstat_expected`, `rm_physstats_cstat_expected_f32` | `cstatExpected` |
| `rm_physstats_wstat`, `rm_physstats_wstat_f32` | `wstat` |

## More on numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

### 0.1.2

Uncertainty propagation: `Measured` overloads and `Propagate` methods for every in-scope function.

Java 22 binding for all C functions, with f64 and f32 overloads, immutable result records and detailed exceptions.

## Technical notes

From a checkout, `tools/gate.sh` builds and tests a jar for the current platform offline in
`target/java/ricemath-phys-stats.jar`.

The `Maven jar` workflow builds one jar containing every platform above and replays it on
each native runner. Manual runs build and test only. A pushed `v*` tag matching the POM and
Cargo version can publish through the protected `maven-central` environment, using the existing
`MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `MAVEN_GPG_KEY` (armored signing key) and
`MAVEN_GPG_PASSPHRASE` secrets. An existing Maven Central version is skipped. The workflow also
attaches source and Javadoc jars and signs the publication. No account or secret is created by it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

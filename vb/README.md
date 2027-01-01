# ricemath-phys-stats for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations.

This page is for Visual Basic (VB.NET) on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.PhysStats`. This is the C# assembly of this library: there is no second wrapper. Visual Basic for Applications (VBA) in Office is not covered. For Office, use the page [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.PhysStats --version 0.1.2
```

If the registry does not have this version, build it from the source. Use a copy of this repository:

```sh
cargo build --release -p ricemath-phys-stats-capi
```

Add a project reference to `csharp/src/RiceMath.PhysStats.csproj` in your Visual Basic project file. Give the path of the project file in the copy:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.PhysStats.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_PHYS_STATS_LIB` to the full path of the C library that `cargo build` made in `target/release/`. On Linux this file is `libricemath_phys_stats_capi.so`. The assembly needs .NET 10 or newer. When it cannot find the library, the exception message names the variable and the file name.

## Complete example

Save this as `Program.vb` in a project that has the reference:

```vb
Imports System.Globalization
Imports RiceMath.PhysStats

Module Program
    Sub Main()
        Dim invariant = CultureInfo.InvariantCulture
        Console.WriteLine("Normal upper tail at zero = " & PhysStats.NormalSf(0.0).ToString(invariant))
        Dim result = PhysStats.DiscoveryPValue(10UI, 3.2)
        Console.WriteLine("p = " & result.P.ToString("0.000000e+00", invariant))
        Console.WriteLine("Z = " & result.Z.ToString("0.0000", invariant))
        Try
            PhysStats.ZFromP(-1.0)
        Catch ex As PhysStatsException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field)
        End Try
    End Sub
End Module
```

Set `RICEMATH_PHYS_STATS_LIB` to the native library and run the program. It prints:

```output
Normal upper tail at zero = 0.5
p = 1.761888e-03
Z = 2.9179
InvalidInput: p
```

## Errors

Every function either returns a value or throws `PhysStatsException`. The example above catches an invalid p-value and prints its kind and field. The exception has these properties: `Kind`, `Code`, `Position`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`, `Field` and `Reason`. `Message` holds the kind, the argument position, the field and the reason. No function returns a status code, and the program keeps running after the exception.

`Kind` is the enum `PhysStatsErrorKind`: `Ok`, `InvalidInput`, `NoValue`, `NullPointer`, `Panic` and `UnknownError`. `Position` is the one-based number of the input at fault, or zero.

## Numbers with an uncertainty

Plain calls do not change. This section is only for inputs that have a standard deviation. Give a `Measured(value, stdDev)` for each real input, in the order of the plain call. Counts stay plain numbers. `Measured.Exact(x)` is an exact input. The result is an `UncertainResult` with `Value` (the same bits as the plain result), `StdDev`, `Gradient` and `Warnings`.

```vb
Dim r As UncertainResult = PhysStats.PoissonSf(10UI, New Measured(3.2, 0.3))
Console.WriteLine("p = " & r.Value.ToString("0.000000", Globalization.CultureInfo.InvariantCulture) & " +/- " & r.StdDev.ToString("0.000000", Globalization.CultureInfo.InvariantCulture))
```

It prints `p = 0.001762 +/- 0.001186`.

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method.

A function with more than one output gives an `IReadOnlyList(Of UncertainOutput)`. `IsAvailable` tells if an output has a result. `Get()` throws a `PhysStatsException` of kind `Unavailable` for an output that is not available.

When the value plus or minus two standard deviations of an input leaves its range, the result is complete and has a warning that names the input. A negative, infinite or NaN standard deviation throws a `PhysStatsException` of kind `BadStdDev`.

## Types

Use `Double` inputs for the f64 form. Use `Single` inputs, such as `3.2F`, for the f32 form. Counts use `UInteger` and are limited to 0 through 1,000,000. Means are expected event counts. Probabilities and ratios have no units. Significances are Gaussian standard deviations. Input names follow the mathematical notation, written in camel case: `sigma_b` is `sigmaB`.

Several results come back as a structure: `PValueZ(P, Z)`, `Interval(Lower, Upper)`, `CountInterval(Lower, Upper)`, `ClsValues(Clsb, Clb, Cls)` and `ExpectedLimits(MinusTwoSigma, MinusOneSigma, Median, PlusOneSigma, PlusTwoSigma)`. The f32 forms have the suffix `F32`, except `CountInterval`. Functions can be called from many threads at the same time.

## Functions

Each function has one entry below. Each entry gives the form of the call in Visual Basic and its words. The words are the same as on the page [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md).

| Function | What it does |
| --- | --- |
| `AsimovDiscoveryZ` | Tells you how strong a signal of size `s` over a background `b` will look on average. |
| `AsimovDiscoveryZUnc` | Does the same as `asimov_discovery_z`, and also counts the doubt about the background. |
| `AsimovExclusionZ` | Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. |
| `NormalSf` | Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. |
| `NormalCdf` | Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. |
| `ZFromP` | Tells you how many standard deviations a p-value is worth. |
| `PValueFromQ` | Turns a test statistic `q` into a p-value and a significance. |
| `PValueQTilde` | Does the same for the one-sided limit statistic, which cannot go below zero signal. |
| `ClsFromQ` | Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. |
| `ExpectedClsLimit` | Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. |
| `GrossVitellsPGlobal` | Tells you the chance that a peak this high shows up anywhere in your search range. |
| `TrialsFactor` | Tells you how many times larger the global p-value is than the local one. |
| `SidakPGlobal` | Tells you the chance that at least one of several independent trials gives a p-value this small. |
| `LiMaZ` | Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. |
| `OnoffProfileB` | Tells you the best fit for the background when the signal is fixed to `s`. |
| `OnoffQ` | Gives you the test statistic for a signal `s` in an on/off search. |
| `PoissonPmf` | Tells you how likely it is to count exactly `n` events when you expect `mu`. |
| `PoissonCdf` | Tells you how likely it is to count `n` events or fewer when you expect `mu`. |
| `PoissonSf` | Tells you how likely it is to count `n` events or more when you expect `mu`. |
| `ClsValues` | Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. |
| `ClsUpperLimit` | Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. |
| `ClsExpectedLimits` | Tells you the limits that you expect to get when only the background is present. |
| `DiscoveryPValue` | Tells you how likely it is that the background alone gives `n` events or more. |
| `LrDiscoveryZ` | Tells you the significance of `n` events over a background `b` by the likelihood ratio. |
| `DiscoveryCount` | Tells you the smallest count that would be a discovery at significance `z` over a background `b`. |
| `FcAcceptance` | Tells you which counts the method accepts when the true signal is `mu`. |
| `FcInterval` | Gives you the range of signal values that fit your count `n` over a background `b`. |
| `UpperLimit` | Tells you the largest average that still fits a count of `n` events at your confidence level. |
| `LowerLimit` | Tells you the smallest average that still fits a count of `n` events at your confidence level. |
| `CentralInterval` | Gives you a low and a high value for the average that fit a count of `n` events. |
| `BetaCdf` | Gives you the chance that a beta-distributed number is at most `x`. |
| `BetaQuantile` | Gives you the `x` where the beta chance reaches `p`. |
| `FractionIntervalBayes` | Gives you the range of a fraction from the Bayesian posterior. |
| `FractionMedianBayes` | Gives you the middle value of the posterior of a fraction. |
| `FractionIntervalExact` | Gives you the Clopper-Pearson range of a fraction. |
| `FractionIntervalWilson` | Gives you the Wilson score range of a fraction. |
| `CountRatioInterval` | Gives you limits for the ratio of the rates of two counts. |
| `HardnessRatioInterval` | Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts. |
| `Cash` | Gives you the Cash statistic of counts against a model. |
| `Cstat` | Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. |
| `CstatExpected` | Gives you the mean and variance of the C-statistic when the counts follow the model. |
| `Wstat` | Gives you the W statistic for on/off counts with a free background. |
| `OnoffPBi` | Gives you the binomial p-value of an on/off count. |
| `OnoffZBi` | Gives you the significance of an on/off count from the binomial p-value. |
| `FcGaussAcceptance` | Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. |
| `FcGaussInterval` | Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. |
| `FcGaussIntervalSigma` | Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. |

### AsimovDiscoveryZ

```vb
Function AsimovDiscoveryZ(s As Double, b As Double) As Double
Function AsimovDiscoveryZ(s As Single, b As Single) As Single
```

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### AsimovDiscoveryZUnc

```vb
Function AsimovDiscoveryZUnc(s As Double, b As Double, sigmaB As Double) As Double
Function AsimovDiscoveryZUnc(s As Single, b As Single, sigmaB As Single) As Single
```

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.
- `sigma_b`: the uncertainty of the background count. No unit. A finite number, 0 or more.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### AsimovExclusionZ

```vb
Function AsimovExclusionZ(s As Double, b As Double) As Double
Function AsimovExclusionZ(s As Single, b As Single) As Single
```

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### NormalSf

```vb
Function NormalSf(z As Double) As Double
Function NormalSf(z As Single) As Single
```

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the complementary error function, so small tails stay exact.

### NormalCdf

```vb
Function NormalCdf(z As Double) As Double
Function NormalCdf(z As Single) As Single
```

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the error function.

### ZFromP

```vb
Function ZFromP(p As Double) As Double
Function ZFromP(p As Single) As Single
```

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### PValueFromQ

```vb
Function PValueFromQ(q As Double) As PValueZ
Function PValueFromQ(q As Single) As PValueZF32
```

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### PValueQTilde

```vb
Function PValueQTilde(q As Double, muOverSigma As Double) As PValueZ
Function PValueQTilde(q As Single, muOverSigma As Single) As PValueZF32
```

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the asymptotic formula with a boundary at zero signal.

### ClsFromQ

```vb
Function ClsFromQ(q As Double, qAsimov As Double) As Double
Function ClsFromQ(q As Single, qAsimov As Single) As Single
```

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

### ExpectedClsLimit

```vb
Function ExpectedClsLimit(sigma As Double, cl As Double, nSigma As Double) As Double
Function ExpectedClsLimit(sigma As Single, cl As Single, nSigma As Single) As Single
```

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).

**Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### GrossVitellsPGlobal

```vb
Function GrossVitellsPGlobal(q As Double, nRef As Double, qRef As Double) As Double
Function GrossVitellsPGlobal(q As Single, nRef As Single, qRef As Single) As Single
```

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### TrialsFactor

```vb
Function TrialsFactor(q As Double, nRef As Double, qRef As Double) As Double
Function TrialsFactor(q As Single, nRef As Single, qRef As Single) As Single
```

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the local p-value is too small for the type (`Error::NoValue`).

**Method:** It divides `gross_vitells_p_global` by the local p-value.

### SidakPGlobal

```vb
Function SidakPGlobal(pLocal As Double, trials As Double) As Double
Function SidakPGlobal(pLocal As Single, trials As Single) As Single
```

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### LiMaZ

```vb
Function LiMaZ(nOn As UInteger, nOff As UInteger, alpha As Double) As Double
Function LiMaZ(nOn As UInteger, nOff As UInteger, alpha As Single) As Single
```

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio (equation 17 of Li and Ma).

### OnoffProfileB

```vb
Function OnoffProfileB(nOn As UInteger, nOff As UInteger, tau As Double, s As Double) As Double
Function OnoffProfileB(nOn As UInteger, nOff As UInteger, tau As Single, s As Single) As Single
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

### OnoffQ

```vb
Function OnoffQ(nOn As UInteger, nOff As UInteger, tau As Double, s As Double) As Double
Function OnoffQ(nOn As UInteger, nOff As UInteger, tau As Single, s As Single) As Single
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

### PoissonPmf

```vb
Function PoissonPmf(n As UInteger, mu As Double) As Double
Function PoissonPmf(n As UInteger, mu As Single) As Single
```

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It works in logarithms, so large counts do not overflow.

### PoissonCdf

```vb
Function PoissonCdf(n As UInteger, mu As Double) As Double
Function PoissonCdf(n As UInteger, mu As Single) As Single
```

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### PoissonSf

```vb
Function PoissonSf(n As UInteger, mu As Double) As Double
Function PoissonSf(n As UInteger, mu As Single) As Single
```

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

### ClsValues

```vb
Function ClsValues(n As UInteger, s As Double, b As Double) As ClsValues
Function ClsValues(n As UInteger, s As Single, b As Single) As ClsValuesF32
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

### ClsUpperLimit

```vb
Function ClsUpperLimit(n As UInteger, b As Double, cl As Double) As Double
Function ClsUpperLimit(n As UInteger, b As Single, cl As Single) As Single
```

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the signal, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the search for the root fails (`Error::NoValue`).

**Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### ClsExpectedLimits

```vb
Function ClsExpectedLimits(b As Double, cl As Double) As ExpectedLimits
Function ClsExpectedLimits(b As Single, cl As Single) As ExpectedLimitsF32
```

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### DiscoveryPValue

```vb
Function DiscoveryPValue(n As UInteger, b As Double) As PValueZ
Function DiscoveryPValue(n As UInteger, b As Single) As PValueZF32
```

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### LrDiscoveryZ

```vb
Function LrDiscoveryZ(n As UInteger, b As Double) As Double
Function LrDiscoveryZ(n As UInteger, b As Single) As Single
```

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio test statistic.

### DiscoveryCount

```vb
Function DiscoveryCount(b As Double, z As Double) As UInteger
Function DiscoveryCount(b As Single, z As Single) As UInteger
```

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### FcAcceptance

```vb
Function FcAcceptance(mu As Double, b As Double, cl As Double) As CountInterval
Function FcAcceptance(mu As Single, b As Single, cl As Single) As CountInterval
```

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

**Inputs:**
- `mu`: the signal mean you test. An expected count (no unit). A finite number from 0 to 10,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of whole counts. Counts between them are accepted.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`). The sum `mu + b` must also be at most 10,000,000.

**Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### FcInterval

```vb
Function FcInterval(n As UInteger, b As Double, cl As Double, step As Double, muMax As Double) As Interval
Function FcInterval(n As UInteger, b As Single, cl As Single, step As Single, muMax As Single) As IntervalF32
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

### UpperLimit

```vb
Function UpperLimit(n As UInteger, cl As Double) As Double
Function UpperLimit(n As UInteger, cl As Single) As Single
```

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

### LowerLimit

```vb
Function LowerLimit(n As UInteger, cl As Double) As Double
Function LowerLimit(n As UInteger, cl As Single) As Single
```

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

### CentralInterval

```vb
Function CentralInterval(n As UInteger, cl As Double) As Interval
Function CentralInterval(n As UInteger, cl As Single) As IntervalF32
```

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It puts half of the missing probability in each tail.

### BetaCdf

```vb
Function BetaCdf(x As Double, a As Double, b As Double) As Double
Function BetaCdf(x As Single, a As Single, b As Single) As Single
```

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:** `x` from 0 to 1; the shapes `a` and `b`, finite and above 0.

**Result:** A probability from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### BetaQuantile

```vb
Function BetaQuantile(p As Double, a As Double, b As Double) As Double
Function BetaQuantile(p As Single, a As Single, b As Single) As Single
```

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:** `p` from 0 to 1; the shapes `a` and `b`, finite and above 0.

**Result:** A number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionIntervalBayes

```vb
Function FractionIntervalBayes(k As UInteger, n As UInteger, cl As Double, Optional priorA As Double = 1.0, Optional priorB As Double = 1.0) As Interval
Function FractionIntervalBayes(k As UInteger, n As UInteger, cl As Single, Optional priorA As Single = 1.0F, Optional priorB As Single = 1.0F) As IntervalF32
```

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1; the prior shapes, above 0 (1 and 1 is a uniform prior).

**Result:** `Lower` and `Upper`, fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionMedianBayes

```vb
Function FractionMedianBayes(k As UInteger, n As UInteger, Optional priorA As Double = 1.0, Optional priorB As Double = 1.0) As Double
Function FractionMedianBayes(k As UInteger, n As UInteger, Optional priorA As Single = 1.0F, Optional priorB As Single = 1.0F) As Single
```

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:** as for `FractionIntervalBayes`, without `cl`.

**Result:** A fraction from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionIntervalExact

```vb
Function FractionIntervalExact(k As UInteger, n As UInteger, cl As Double) As Interval
Function FractionIntervalExact(k As UInteger, n As UInteger, cl As Single) As IntervalF32
```

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1.

**Result:** `Lower` and `Upper`, fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionIntervalWilson

```vb
Function FractionIntervalWilson(k As UInteger, n As UInteger, cl As Double) As Interval
Function FractionIntervalWilson(k As UInteger, n As UInteger, cl As Single) As IntervalF32
```

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1.

**Result:** `Lower` and `Upper`, fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### CountRatioInterval

```vb
Function CountRatioInterval(a As UInteger, b As UInteger, exposureA As Double, exposureB As Double, cl As Double, Optional method As RatioMethod = RatioMethod.Exact, Optional priorA As Double = 0.5, Optional priorB As Double = 0.5) As RatioInterval
Function CountRatioInterval(a As UInteger, b As UInteger, exposureA As Single, exposureB As Single, cl As Single, Optional method As RatioMethod = RatioMethod.Exact, Optional priorA As Single = 0.5F, Optional priorB As Single = 0.5F) As RatioIntervalF32
```

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Inputs:** `a` and `b` counts; exposures above 0; `cl` above 0 and below 1; `method` `Exact`, `Wilson` or `Bayes`; priors above 0, used by `Bayes` only.

**Result:** `Lower`, `Upper` and `Kind`. The upper limit may not exist, for example when `b` is 0. Then `Upper` is `null` and `Kind` is `RatioKind.AbsentLimit`. It is never a large number or 0. Otherwise `Kind` is `RatioKind.Ok`.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### HardnessRatioInterval

```vb
Function HardnessRatioInterval(hard As UInteger, soft As UInteger, exposureHard As Double, exposureSoft As Double, cl As Double, Optional method As RatioMethod = RatioMethod.Exact, Optional priorA As Double = 0.5, Optional priorB As Double = 0.5) As RatioInterval
Function HardnessRatioInterval(hard As UInteger, soft As UInteger, exposureHard As Single, exposureSoft As Single, cl As Single, Optional method As RatioMethod = RatioMethod.Exact, Optional priorA As Single = 0.5F, Optional priorB As Single = 0.5F) As RatioIntervalF32
```

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:** as for `CountRatioInterval`.

**Result:** `Lower` and `Upper` inside -1 to 1. Both limits always exist, so `Kind` is `RatioKind.Ok`.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### Cash

```vb
Function Cash(counts As ReadOnlySpan(Of UInteger), model As ReadOnlySpan(Of Double)) As Double
Function Cash(counts As ReadOnlySpan(Of UInteger), model As ReadOnlySpan(Of Single)) As Single
```

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:** `counts` of the bins, each 0 to 1,000,000; `model`, the expected counts, each above 0, as many as `counts`.

**Result:** The Cash statistic.

**It fails when:** an input is outside its allowed range (`PhysStatsException`), or the arrays differ in length (`ArgumentException`).

### Cstat

```vb
Function Cstat(counts As ReadOnlySpan(Of UInteger), model As ReadOnlySpan(Of Double)) As Double
Function Cstat(counts As ReadOnlySpan(Of UInteger), model As ReadOnlySpan(Of Single)) As Single
```

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:** as for `Cash`.

**Result:** The C statistic.

**It fails when:** as for `Cash`.

### CstatExpected

```vb
Function CstatExpected(model As ReadOnlySpan(Of Double)) As Interval
Function CstatExpected(model As ReadOnlySpan(Of Single)) As IntervalF32
```

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:** `model`, the expected counts, each above 0 and at most 900,000.

**Result:** `Lower` is the mean and `Upper` is the variance.

**It fails when:** an input is outside its allowed range (`PhysStatsException`).

### Wstat

```vb
Function Wstat(onCounts As ReadOnlySpan(Of UInteger), offCounts As ReadOnlySpan(Of UInteger), tau As Double, modelSignal As ReadOnlySpan(Of Double)) As Double
Function Wstat(onCounts As ReadOnlySpan(Of UInteger), offCounts As ReadOnlySpan(Of UInteger), tau As Single, modelSignal As ReadOnlySpan(Of Single)) As Single
```

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:** `onCounts` and `offCounts`, each 0 to 1,000,000, of the same length; `tau`, the off exposure divided by the on exposure, above 0; `modelSignal`, 0 or more per bin.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range (`PhysStatsException`), or the arrays differ in length (`ArgumentException`).
### OnoffPBi

```vb
Function OnoffPBi(nOn As UInteger, nOff As UInteger, tau As Double) As Double
Function OnoffPBi(nOn As UInteger, nOff As UInteger, tau As Single) As Single
```

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the p-value in 0 to 1. For `n_on = 0` it is 1.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or the incomplete beta function has no value (`Error::NoValue`).

**Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

### OnoffZBi

```vb
Function OnoffZBi(nOn As UInteger, nOff As UInteger, tau As Double) As Double
Function OnoffZBi(nOn As UInteger, nOff As UInteger, tau As Single) As Single
```

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 1 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the significance in standard deviations. It is negative when the p-value is above 1/2.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`Error::NoValue`).

**Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

### FcGaussAcceptance

```vb
Function FcGaussAcceptance(m As Double, cl As Double) As Interval
Function FcGaussAcceptance(m As Single, cl As Single) As IntervalF32
```

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

**It fails when:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).

**Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### FcGaussInterval

```vb
Function FcGaussInterval(x As Double, cl As Double) As Interval
Function FcGaussInterval(x As Single, cl As Single) As IntervalF32
```

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

**It fails when:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).

**Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### FcGaussIntervalSigma

```vb
Function FcGaussIntervalSigma(x As Double, sigma As Double, cl As Double) As Interval
Function FcGaussIntervalSigma(x As Single, sigma As Single, cl As Single) As IntervalF32
```

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

Not in this language: onoff_profile_b_batch, batch_kernel

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

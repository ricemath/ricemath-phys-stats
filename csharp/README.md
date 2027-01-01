# ricemath-phys-stats for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

C# and other .NET 10 programs call the same native statistics library through source-generated P/Invoke (`LibraryImport`).
The assembly is `RiceMath.PhysStats`. It has no third-party package.

## Install

```sh
dotnet add package RiceMath.PhysStats --version 0.1.2
```

If the registry does not have this version, build it from the source. Use a copy of this repository:

```sh
cargo build --release -p ricemath-phys-stats-capi
dotnet build csharp/src/RiceMath.PhysStats.csproj -c Release
dotnet add reference csharp/src/RiceMath.PhysStats.csproj
```

Run `dotnet add reference` in the folder of your own project, and give the path of the project file in the copy.

The package carries the native library for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and
win-x64, in `runtimes/<rid>/native/`. It has no package dependency. The platform win-arm64 is not built, so
the package has no library for it. On win-arm64, build the library from this repository and set
`RICEMATH_PHYS_STATS_LIB`.

To use the source instead, use a copy of this repository:

```sh
cargo build --release -p ricemath-phys-stats-capi
dotnet build csharp/src/RiceMath.PhysStats.csproj -c Release
dotnet add reference csharp/src/RiceMath.PhysStats.csproj
```

Run `dotnet add reference` in the folder of your own project, and give the path of the project file in the copy.
To build the package from the source, run `bash csharp/pack.sh` after `cargo build --release -p ricemath-phys-stats-capi`.
It writes `target/csharp/pkg/RiceMath.PhysStats.<version>.nupkg` and runs the C# test program against that package.

Reference `RiceMath.PhysStats.dll` from your project. The assembly needs .NET 10 or later.
It finds the native library in this order:

1. The file named by the environment variable `RICEMATH_PHYS_STATS_LIB`.
2. The file in `runtimes/<os>-<arch>/native/` next to your program, when a package carries it.
3. The system search path, by the file name `libricemath_phys_stats_capi.so` on Linux,
   `libricemath_phys_stats_capi.dylib` on macOS and `ricemath_phys_stats_capi.dll` on Windows.

When none of these works, the exception message names the variable and the expected file name.

## Complete example

Save this as `Program.cs` in a project that references the assembly:

```csharp
using System.Globalization;
using RiceMath.PhysStats;

Console.WriteLine("Normal upper tail at zero = " + PhysStats.NormalSf(0.0).ToString(CultureInfo.InvariantCulture));
var result = PhysStats.DiscoveryPValue(10, 3.2);
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"p = {result.P:0.000000e+00}"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Z = {result.Z:0.0000}"));
try
{
    PhysStats.ZFromP(-1.0);
}
catch (PhysStatsException error)
{
    Console.WriteLine(error.Kind + ": " + error.Field);
}
```

Set `RICEMATH_PHYS_STATS_LIB` to the native library and run the program. It prints:

```output
Normal upper tail at zero = 0.5
p = 1.761888e-03
Z = 2.9179
InvalidInput: p
```

### F#

```fsharp
open RiceMath.PhysStats

let result = PhysStats.DiscoveryPValue(10u, 3.2)
printfn "Z = %.4f" result.Z
try
    PhysStats.ZFromP(-1.0) |> ignore
with :? PhysStatsException as error ->
    printfn "%A: %s" error.Kind error.Field
```

It prints `Z = 2.9179` and `InvalidInput: p`.

### Visual Basic

```vb
Imports RiceMath.PhysStats

Module Program
    Sub Main()
        Dim result = PhysStats.DiscoveryPValue(10UI, 3.2)
        Console.WriteLine("Z = " & result.Z.ToString("0.0000", Globalization.CultureInfo.InvariantCulture))
        Try
            PhysStats.ZFromP(-1.0)
        Catch ex As PhysStatsException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field)
        End Try
    End Sub
End Module
```

It prints `Z = 2.9179` and `InvalidInput: p`.

## Errors

Every method either returns a value or throws `PhysStatsException`. The example above catches an invalid p-value and prints its kind and field.
The exception has these properties: `Kind`, `Code`, `Position`, `Set`, `Expected`, `Found`, `Index`,
`ExpectedValue`, `FoundValue`, `Field` and `Reason`. `Message` holds the kind, the argument position, the field and the reason.
No method returns a status code, and the process keeps running after the exception.

`Kind` is the enum `PhysStatsErrorKind`: `Ok`, `InvalidInput`, `NoValue`, `NullPointer`, `Panic` and `UnknownError`.
`Position` is the one-based number of the input at fault, or zero.
`Set` uses bits 1, 2, 4, 8 and 16 for `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`, in that order.

## Numbers with an uncertainty

Plain calls do not change: the same signature, the same result bits and no new argument. This section is only for
the case where your inputs have a standard deviation.

To change a plain call into an uncertain call, give a `Measured(value, stdDev)` for each real input, in the order of the
plain call. Counts stay plain numbers. `Measured.Exact(x)` is an exact input. The result of a function with one output is an
`UncertainResult` with `Value` (the same bits as the plain result), `StdDev`, `Gradient` and `Warnings`.

```csharp
double p = PhysStats.PoissonSf(10, 3.2);                              // plain
UncertainResult r = PhysStats.PoissonSf(10, new Measured(3.2, 0.3));  // uncertain
Console.WriteLine($"p = {p:0.000000}");
Console.WriteLine($"p = {r.Value:0.000000} +/- {r.StdDev:0.000000}");
```

```output
p = 0.001762
p = 0.001762 +/- 0.001186
```

A function with more than one output gives an `IReadOnlyList<UncertainOutput>`. `IsAvailable` tells if an output has a
result. `Get()` throws a `PhysStatsException` of kind `Unavailable`, with the reason, for an output that is not available.

When the value plus or minus two standard deviations of an input leaves its range, the result is complete and has a warning
that names the input. `ToString` shows the warnings:

```csharp
var z = PhysStats.AsimovDiscoveryZ(new Measured(0.5, 0.4), new Measured(100.0, 1.0));
Console.WriteLine($"Z = {z.Value:0.0000} +/- {z.StdDev:0.0000}");
Console.WriteLine(z.Warnings[0]);
```

```output
Z = 0.0500 +/- 0.0399
near_limit: s
```

Each uncertain overload has a lower-level method with the ending `Propagate`. It takes `ReadOnlySpan<double>` for the values
and the standard deviations, and an optional row-major correlation matrix (empty means independent inputs). A negative,
infinite or NaN standard deviation throws a `PhysStatsException` of kind `BadStdDev`; a bad correlation matrix throws kind
`BadCorrelation`. The functions are the same as in the list below.

## Types, units and threads

Use `double` inputs for the f64 form. Use `float` inputs, such as `3.2f`, for the f32 form.
Counts use `uint` and are limited to 0 through 1,000,000.
Means are expected event counts, limited to 10,000,000 where the function says so.
Probabilities and ratios have no units. Significances are Gaussian standard deviations.
Input names follow the mathematical notation, written in camel case: `sigma_b` is `sigmaB` and `mu_max` is `muMax`.

Scalar results are `double`, `float` or `uint`. Several results come back as a `readonly record struct`:
`PValueZ(P, Z)`, `Interval(Lower, Upper)`, `CountInterval(Lower, Upper)`, `ClsValues(Clsb, Clb, Cls)` and
`ExpectedLimits(MinusTwoSigma, MinusOneSigma, Median, PlusOneSigma, PlusTwoSigma)`.
The f32 forms have the suffix `F32`, except `CountInterval`, which always holds integers.
Methods can be called from many threads at the same time.

## C functions without a method

The C exports ending in `_ratio` or `_i64`, when the plain export exists, have no
C# method yet: the forms of this language come with its own task.
The coverage test still checks every plain export and every `_f32` form.

The C library has no function that takes a slice or a callback, so no method needs a `ReadOnlySpan` or a delegate.
Some C functions have no method, because the exception already gives their result:

- `rm_physstats_error_kind`: the kind of a status code. The exception holds the kind as `Kind`, and no status code reaches the caller.
- `rm_physstats_error_kind_name`: the name of a kind. Use `Kind.ToString()`.

`rm_physstats_version` is `PhysStats.Version()`.
Not in this language: onoff_profile_b_batch, batch_kernel

## Functions

### AsimovDiscoveryZ

```csharp
double AsimovDiscoveryZ(double s, double b)
float AsimovDiscoveryZ(float s, float b)
```

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### AsimovDiscoveryZUnc

```csharp
double AsimovDiscoveryZUnc(double s, double b, double sigmaB)
float AsimovDiscoveryZUnc(float s, float b, float sigmaB)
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

```csharp
double AsimovExclusionZ(double s, double b)
float AsimovExclusionZ(float s, float b)
```

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Method:** It uses the Asimov data set in the profile likelihood ratio.

### NormalSf

```csharp
double NormalSf(double z)
float NormalSf(float z)
```

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the complementary error function, so small tails stay exact.

### NormalCdf

```csharp
double NormalCdf(double z)
float NormalCdf(float z)
```

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Method:** It uses the error function.

### ZFromP

```csharp
double ZFromP(double p)
float ZFromP(float p)
```

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### PValueFromQ

```csharp
PValueZ PValueFromQ(double q)
PValueZF32 PValueFromQ(float q)
```

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### PValueQTilde

```csharp
PValueZ PValueQTilde(double q, double muOverSigma)
PValueZF32 PValueQTilde(float q, float muOverSigma)
```

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the asymptotic formula with a boundary at zero signal.

### ClsFromQ

```csharp
double ClsFromQ(double q, double qAsimov)
float ClsFromQ(float q, float qAsimov)
```

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It divides the two Gaussian tails of the asymptotic formulas.

### ExpectedClsLimit

```csharp
double ExpectedClsLimit(double sigma, double cl, double nSigma)
float ExpectedClsLimit(float sigma, float cl, float nSigma)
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

```csharp
double GrossVitellsPGlobal(double q, double nRef, double qRef)
float GrossVitellsPGlobal(float q, float nRef, float qRef)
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

```csharp
double TrialsFactor(double q, double nRef, double qRef)
float TrialsFactor(float q, float nRef, float qRef)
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

```csharp
double SidakPGlobal(double pLocal, double trials)
float SidakPGlobal(float pLocal, float trials)
```

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### LiMaZ

```csharp
double LiMaZ(uint nOn, uint nOff, double alpha)
float LiMaZ(uint nOn, uint nOff, float alpha)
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

```csharp
double OnoffProfileB(uint nOn, uint nOff, double tau, double s)
float OnoffProfileB(uint nOn, uint nOff, float tau, float s)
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

```csharp
double OnoffQ(uint nOn, uint nOff, double tau, double s)
float OnoffQ(uint nOn, uint nOff, float tau, float s)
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

```csharp
double PoissonPmf(uint n, double mu)
float PoissonPmf(uint n, float mu)
```

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It works in logarithms, so large counts do not overflow.

### PoissonCdf

```csharp
double PoissonCdf(uint n, double mu)
float PoissonCdf(uint n, float mu)
```

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### PoissonSf

```csharp
double PoissonSf(uint n, double mu)
float PoissonSf(uint n, float mu)
```

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Method:** It uses the upper tail directly, so a small tail keeps its digits.

### ClsValues

```csharp
ClsValues ClsValues(uint n, double s, double b)
ClsValuesF32 ClsValues(uint n, float s, float b)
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

```csharp
double ClsUpperLimit(uint n, double b, double cl)
float ClsUpperLimit(uint n, float b, float cl)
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

```csharp
ExpectedLimits ClsExpectedLimits(double b, double cl)
ExpectedLimitsF32 ClsExpectedLimits(float b, float cl)
```

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a quantile count passes 1,000,000 or the root search fails (`Error::NoValue`).

**Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### DiscoveryPValue

```csharp
PValueZ DiscoveryPValue(uint n, double b)
PValueZF32 DiscoveryPValue(uint n, float b)
```

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### LrDiscoveryZ

```csharp
double LrDiscoveryZ(uint n, double b)
float LrDiscoveryZ(uint n, float b)
```

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It uses the signed square root of the likelihood ratio test statistic.

### DiscoveryCount

```csharp
uint DiscoveryCount(double b, double z)
uint DiscoveryCount(float b, float z)
```

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### FcAcceptance

```csharp
CountInterval FcAcceptance(double mu, double b, double cl)
CountInterval FcAcceptance(float mu, float b, float cl)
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

```csharp
Interval FcInterval(uint n, double b, double cl, double step, double muMax)
IntervalF32 FcInterval(uint n, float b, float cl, float step, float muMax)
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

```csharp
double UpperLimit(uint n, double cl)
float UpperLimit(uint n, float cl)
```

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose lower tail equals `1 - cl`.

### LowerLimit

```csharp
double LowerLimit(uint n, double cl)
float LowerLimit(uint n, float cl)
```

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It solves for the mean whose upper tail equals `1 - cl`.

### CentralInterval

```csharp
Interval CentralInterval(uint n, double cl)
IntervalF32 CentralInterval(uint n, float cl)
```

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Method:** It puts half of the missing probability in each tail.

### BetaCdf

```csharp
double BetaCdf(double x, double a, double b)
float BetaCdf(float x, float a, float b)
```

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:** `x` from 0 to 1; the shapes `a` and `b`, finite and above 0.

**Result:** A probability from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### BetaQuantile

```csharp
double BetaQuantile(double p, double a, double b)
float BetaQuantile(float p, float a, float b)
```

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:** `p` from 0 to 1; the shapes `a` and `b`, finite and above 0.

**Result:** A number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionIntervalBayes

```csharp
Interval FractionIntervalBayes(uint k, uint n, double cl, double priorA = 1.0, double priorB = 1.0)
IntervalF32 FractionIntervalBayes(uint k, uint n, float cl, float priorA = 1.0f, float priorB = 1.0f)
```

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1; the prior shapes, above 0 (1 and 1 is a uniform prior).

**Result:** `Lower` and `Upper`, fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionMedianBayes

```csharp
double FractionMedianBayes(uint k, uint n, double priorA = 1.0, double priorB = 1.0)
float FractionMedianBayes(uint k, uint n, float priorA = 1.0f, float priorB = 1.0f)
```

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:** as for `FractionIntervalBayes`, without `cl`.

**Result:** A fraction from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionIntervalExact

```csharp
Interval FractionIntervalExact(uint k, uint n, double cl)
IntervalF32 FractionIntervalExact(uint k, uint n, float cl)
```

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1.

**Result:** `Lower` and `Upper`, fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### FractionIntervalWilson

```csharp
Interval FractionIntervalWilson(uint k, uint n, double cl)
IntervalF32 FractionIntervalWilson(uint k, uint n, float cl)
```

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:** `k` successes from 0 to `n`; `n` trials; `cl` above 0 and below 1.

**Result:** `Lower` and `Upper`, fractions from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### CountRatioInterval

```csharp
RatioInterval CountRatioInterval(uint a, uint b, double exposureA, double exposureB, double cl, RatioMethod method = RatioMethod.Exact, double priorA = 0.5, double priorB = 0.5)
RatioIntervalF32 CountRatioInterval(uint a, uint b, float exposureA, float exposureB, float cl, RatioMethod method = RatioMethod.Exact, float priorA = 0.5f, float priorB = 0.5f)
```

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Inputs:** `a` and `b` counts; exposures above 0; `cl` above 0 and below 1; `method` `Exact`, `Wilson` or `Bayes`; priors above 0, used by `Bayes` only.

**Result:** `Lower`, `Upper` and `Kind`. The upper limit may not exist, for example when `b` is 0. Then `Upper` is `null` and `Kind` is `RatioKind.AbsentLimit`. It is never a large number or 0. Otherwise `Kind` is `RatioKind.Ok`.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### HardnessRatioInterval

```csharp
RatioInterval HardnessRatioInterval(uint hard, uint soft, double exposureHard, double exposureSoft, double cl, RatioMethod method = RatioMethod.Exact, double priorA = 0.5, double priorB = 0.5)
RatioIntervalF32 HardnessRatioInterval(uint hard, uint soft, float exposureHard, float exposureSoft, float cl, RatioMethod method = RatioMethod.Exact, float priorA = 0.5f, float priorB = 0.5f)
```

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:** as for `CountRatioInterval`.

**Result:** `Lower` and `Upper` inside -1 to 1. Both limits always exist, so `Kind` is `RatioKind.Ok`.

**It fails when:** an input is outside its allowed range or is not a finite number (`PhysStatsException`).

### Cash

```csharp
double Cash(ReadOnlySpan<uint> counts, ReadOnlySpan<double> model)
float Cash(ReadOnlySpan<uint> counts, ReadOnlySpan<float> model)
```

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Inputs:** `counts` of the bins, each 0 to 1,000,000; `model`, the expected counts, each above 0, as many as `counts`.

**Result:** The Cash statistic.

**It fails when:** an input is outside its allowed range (`PhysStatsException`), or the arrays differ in length (`ArgumentException`).

### Cstat

```csharp
double Cstat(ReadOnlySpan<uint> counts, ReadOnlySpan<double> model)
float Cstat(ReadOnlySpan<uint> counts, ReadOnlySpan<float> model)
```

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Inputs:** as for `Cash`.

**Result:** The C statistic.

**It fails when:** as for `Cash`.

### CstatExpected

```csharp
Interval CstatExpected(ReadOnlySpan<double> model)
IntervalF32 CstatExpected(ReadOnlySpan<float> model)
```

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Inputs:** `model`, the expected counts, each above 0 and at most 900,000.

**Result:** `Lower` is the mean and `Upper` is the variance.

**It fails when:** an input is outside its allowed range (`PhysStatsException`).

### Wstat

```csharp
double Wstat(ReadOnlySpan<uint> onCounts, ReadOnlySpan<uint> offCounts, double tau, ReadOnlySpan<double> modelSignal)
float Wstat(ReadOnlySpan<uint> onCounts, ReadOnlySpan<uint> offCounts, float tau, ReadOnlySpan<float> modelSignal)
```

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Inputs:** `onCounts` and `offCounts`, each 0 to 1,000,000, of the same length; `tau`, the off exposure divided by the on exposure, above 0; `modelSignal`, 0 or more per bin.

**Result:** A number, 0 or more.

**It fails when:** an input is outside its allowed range (`PhysStatsException`), or the arrays differ in length (`ArgumentException`).
### OnoffPBi

```csharp
double OnoffPBi(uint nOn, uint nOff, double tau)
float OnoffPBi(uint nOn, uint nOff, float tau)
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

```csharp
double OnoffZBi(uint nOn, uint nOff, double tau)
float OnoffZBi(uint nOn, uint nOff, float tau)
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

```csharp
Interval FcGaussAcceptance(double m, double cl)
IntervalF32 FcGaussAcceptance(float m, float cl)
```

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

**It fails when:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).

**Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### FcGaussInterval

```csharp
Interval FcGaussInterval(double x, double cl)
IntervalF32 FcGaussInterval(float x, float cl)
```

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

**It fails when:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).

**Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### FcGaussIntervalSigma

```csharp
Interval FcGaussIntervalSigma(double x, double sigma, double cl)
IntervalF32 FcGaussIntervalSigma(float x, float sigma, float cl)
```

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

### 0.1.2

C# binding for all C functions, with f64 and f32 forms, immutable result records and detailed exceptions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

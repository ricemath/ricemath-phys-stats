# Ada package ricemath_phys_stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the significance of a count, the limits on a signal and the intervals for a mean.

The Ada package is a native Ada 2022 port of the Rust crate. It needs no other library and no C code. Each function takes numbers and counts, and returns a result record. A result record holds a value or an error: the library raises no exception for bad input.

## Install

If the registry does not have this version, build from a copy of this repository.

With Alire, make a copy of the repository, then add the crate of `ada/alire.toml` from the copy:

```sh
alr with ricemath_phys_stats --use=<path of the copy>/ada
```

Without Alire, add the project file to your own project file and build with `gprbuild`:

```ada
with "path/to/ricemath-phys-stats/ada/ricemath_phys_stats.gpr";
```

Use an Ada 2022 compiler (GNAT 13 or newer) and `gprbuild`.

## Use

Each package of the library is generic over a floating-point type `Real`. Make one instance for the type that you want, for example `Long_Float` for double precision or `Float` for single precision:

```ada
with Ricemath_Phys_Stats.Limits;

package Limits is new Ricemath_Phys_Stats.Limits (Long_Float);
```

The root package `Ricemath_Phys_Stats` holds the constants `Max_Count` (1,000,000 events) and `Max_Mean` (10,000,000 expected events), the `Error` record and the function `Display` that gives the text of an error.

Every function returns a record with the discriminant `Success`. When `Success` is `True`, read `Value`. When it is `False`, read `Fault`. A count is a `Natural`. All other inputs are `Real` numbers. Units are in the section of each function. A significance `Z` is in standard deviations, and a probability has no unit.

## Errors

An `Error` has the kind `Invalid_Input` or `No_Value`. `Invalid_Input` names the first input that is wrong, in the field `Name`, and gives the `Reason`. `No_Value` means that the inputs are valid but no usable result exists. `Display` gives the same text as the Rust crate:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Functions

### asimov_discovery_z

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Ada call:** `Asimov.Asimov_Discovery_Z (S, B : Real) return Asimov.Result`

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Asimov.Result := Asimov.Asimov_Discovery_Z (5.0, 2.0);
```

### asimov_discovery_z_unc

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

**Ada call:** `Asimov.Asimov_Discovery_Z_Unc (S, B, Sigma_B : Real) return Asimov.Result`

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.
- `sigma_b`: the uncertainty of the background count. No unit. A finite number, 0 or more.

**Result:** The expected discovery significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Asimov.Result := Asimov.Asimov_Discovery_Z_Unc (5.0, 2.0, 0.5);
```

### asimov_exclusion_z

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Ada call:** `Asimov.Asimov_Exclusion_Z (S, B : Real) return Asimov.Result`

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `s / b` is not finite.

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Asimov.Result := Asimov.Asimov_Exclusion_Z (5.0, 2.0);
```

### p_value_from_q

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Ada call:** `Asymptotic.P_Value_From_Q (Q : Real) return Asymptotic.Pair_Result`

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Asymptotic.Pair_Result := Asymptotic.P_Value_From_Q (9.0);
```

### p_value_q_tilde

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Ada call:** `Asymptotic.P_Value_Q_Tilde (Q, Mu_Over_Sigma : Real) return Asymptotic.Pair_Result`

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Asymptotic.Pair_Result := Asymptotic.P_Value_Q_Tilde (9.0, 2.0);
```

### cls_from_q

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Ada call:** `Asymptotic.Cls_From_Q (Q, Q_Asimov : Real) return Asymptotic.Result`

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Asymptotic.Result := Asymptotic.Cls_From_Q (4.0, 9.0);
```

### expected_cls_limit

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Ada call:** `Asymptotic.Expected_Cls_Limit (Sigma, Cl, N_Sigma : Real) return Asymptotic.Result`

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is outside the normal range (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Asymptotic.Result := Asymptotic.Expected_Cls_Limit (1.0, 0.95, 0.0);
```

### discovery_p_value

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Ada call:** `Counting.Discovery_P_Value (N : Natural; B : Real) return Counting.Pair_Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the p-value is too small for the type or is not below 1 (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Counting.Pair_Result := Counting.Discovery_P_Value (10, 3.0);
```

### lr_discovery_z

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Ada call:** `Counting.Lr_Discovery_Z (N : Natural; B : Real) return Counting.Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Counting.Result := Counting.Lr_Discovery_Z (10, 3.0);
```

### discovery_count

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Ada call:** `Counting.Discovery_Count (B, Z : Real) return Counting.Count_Result`

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the count would pass 1,000,000 (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Counting.Count_Result := Counting.Discovery_Count (3.0, 5.0);
```

### fc_acceptance

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

**Ada call:** `Fc_Poisson.Fc_Acceptance (Mu, B, Cl : Real) return Fc_Poisson.Acceptance_Result`

**Inputs:**
- `mu`: the signal mean you test. An expected count (no unit). A finite number from 0 to 10,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of whole counts. Counts between them are accepted.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`). The sum `mu + b` must also be at most 10,000,000.

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Fc_Poisson.Acceptance_Result := Fc_Poisson.Fc_Acceptance (1.0, 3.0, 0.9);
```

### fc_interval

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

**Ada call:** `Fc_Poisson.Fc_Interval (N : Natural; B, Cl, Step, Mu_Max : Real) return Fc_Poisson.Interval_Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `step`: the spacing of the signal values to try. A finite number above 0.
- `mu_max`: the largest signal value to try. A finite number, 0 or more. `mu_max / step` must be at most 1,000,000.

**Result:** A pair `[low, high]` of signal values on the grid.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Fc_Poisson.Interval_Result := Fc_Poisson.Fc_Interval (4, 3.0, 0.9, 0.01, 20.0);
```

### gross_vitells_p_global

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Ada call:** `Lee.Gross_Vitells_P_Global (Q, N_Ref, Q_Ref : Real) return Lee.Result`

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Lee.Result := Lee.Gross_Vitells_P_Global (9.0, 3.0, 1.0);
```

### trials_factor

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Ada call:** `Lee.Trials_Factor (Q, N_Ref, Q_Ref : Real) return Lee.Result`

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the local p-value is too small for the type (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Lee.Result := Lee.Trials_Factor (9.0, 3.0, 1.0);
```

### sidak_p_global

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Ada call:** `Lee.Sidak_P_Global (P_Local, Trials : Real) return Lee.Result`

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Lee.Result := Lee.Sidak_P_Global (0.01, 10.0);
```

### central_interval

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Ada call:** `Limits.Central_Interval (N : Natural; Cl : Real) return Limits.Pair_Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Limits.Pair_Result := Limits.Central_Interval (3, 0.9);
```

### lower_limit

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Ada call:** `Limits.Lower_Limit (N : Natural; Cl : Real) return Limits.Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Limits.Result := Limits.Lower_Limit (3, 0.9);
```

### upper_limit

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Ada call:** `Limits.Upper_Limit (N : Natural; Cl : Real) return Limits.Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Limits.Result := Limits.Upper_Limit (3, 0.9);
```

### normal_cdf

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Ada call:** `Normal.Normal_Cdf (Z : Real) return Normal.Result`

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Normal.Result := Normal.Normal_Cdf (1.0);
```

### normal_sf

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Ada call:** `Normal.Normal_Sf (Z : Real) return Normal.Result`

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

**It fails when:** `z` is NaN (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Normal.Result := Normal.Normal_Sf (1.0);
```

### z_from_p

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Ada call:** `Normal.Z_From_P (P : Real) return Normal.Result`

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

**It fails when:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Normal.Result := Normal.Z_From_P (0.01);
```

### li_ma_z

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Ada call:** `Onoff.Li_Ma_Z (N_On, N_Off : Natural; Alpha : Real) return Onoff.Result`

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Onoff.Result := Onoff.Li_Ma_Z (30, 100, 0.2);
```

### onoff_profile_b

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

**Ada call:** `Onoff.Onoff_Profile_B (N_On, N_Off : Natural; Tau, S : Real) return Onoff.Result`

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the fixed signal count. No unit. A finite number, 0 or more.

**Result:** The fitted background in the signal region, as an expected count.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Onoff.Result := Onoff.Onoff_Profile_B (30, 100, 5.0, 2.0);
```

### onoff_q

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

**Ada call:** `Onoff.Onoff_Q (N_On, N_Off : Natural; Tau, S : Real) return Onoff.Result`

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the signal count to test. No unit. A finite number, 0 or more.

**Result:** The test statistic `q`, 0 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Onoff.Result := Onoff.Onoff_Q (30, 100, 5.0, 2.0);
```

### poisson_cdf

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Ada call:** `Poisson.Poisson_Cdf (N : Natural; Mu : Real) return Poisson.Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Poisson.Result := Poisson.Poisson_Cdf (3, 2.5);
```

### poisson_pmf

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Ada call:** `Poisson.Poisson_Pmf (N : Natural; Mu : Real) return Poisson.Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Poisson.Result := Poisson.Poisson_Pmf (3, 2.5);
```

### poisson_sf

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Ada call:** `Poisson.Poisson_Sf (N : Natural; Mu : Real) return Poisson.Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Poisson.Result := Poisson.Poisson_Sf (3, 2.5);
```

### onoff_p_bi

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

**Ada call:** `Z_Bi_Fc_Gauss.Onoff_P_Bi (N_On, N_Off : Natural; Tau : Real) return Z_Bi_Fc_Gauss.Result`

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** The exact binomial p-value, a probability from 0 to 1. No unit. `n_on` of 0 gives 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`. A pair result has `Value (1)` and `Value (2)`.

**Example:**

```ada
P : constant Zbi.Result := Zbi.Onoff_P_Bi (10, 3, 0.5);
```

### onoff_z_bi

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

**Ada call:** `Z_Bi_Fc_Gauss.Onoff_Z_Bi (N_On, N_Off : Natural; Tau : Real) return Z_Bi_Fc_Gauss.Result`

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** The significance in standard deviations, from the smaller tail of the p-value. It is negative for a deficit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `n_on` is 0 or the tail is too small for the type (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`. A pair result has `Value (1)` and `Value (2)`.

**Example:**

```ada
Z : constant Zbi.Result := Zbi.Onoff_Z_Bi (10, 3, 0.5);
```

### fc_gauss_acceptance

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Ada call:** `Z_Bi_Fc_Gauss.Fc_Gauss_Acceptance (M, Cl : Real) return Z_Bi_Fc_Gauss.Pair_Result`

**Inputs:**
- `m`: the true mean, in standard deviations. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** The two ends of the Feldman-Cousins acceptance interval of the measurement, in standard deviations. The lower end is minus infinity for `m` of 0 and `cl` of 0.5 or more.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the level is too close to 1 for the type (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`. A pair result has `Value (1)` and `Value (2)`.

**Example:**

```ada
A : constant Zbi.Pair_Result := Zbi.Fc_Gauss_Acceptance (1.0, 0.9);
```

### fc_gauss_interval

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Ada call:** `Z_Bi_Fc_Gauss.Fc_Gauss_Interval (X, Cl : Real) return Z_Bi_Fc_Gauss.Pair_Result`

**Inputs:**
- `x`: the measurement, in standard deviations. A finite number.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** The lower and upper end of the Feldman-Cousins interval of the mean, in standard deviations. The mean cannot be below 0.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `x` is in no acceptance interval, or the level is too close to 1 (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`. A pair result has `Value (1)` and `Value (2)`.

**Example:**

```ada
G : constant Zbi.Pair_Result := Zbi.Fc_Gauss_Interval (1.0, 0.9);
```

### fc_gauss_interval_sigma

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Ada call:** `Z_Bi_Fc_Gauss.Fc_Gauss_Interval_Sigma (X, Sigma, Cl : Real) return Z_Bi_Fc_Gauss.Pair_Result`

**Inputs:**
- `x`: the measurement. A finite number, in any unit.
- `sigma`: the standard deviation, in the same unit. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** The Feldman-Cousins interval of the mean, in the unit of `x`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a scaled end is not finite (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`. A pair result has `Value (1)` and `Value (2)`.

**Example:**

```ada
G : constant Zbi.Pair_Result := Zbi.Fc_Gauss_Interval_Sigma (2.0, 2.0, 0.9);
```

### cls_upper_limit

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Ada call:** `Counting.Cls_Upper_Limit (N : Natural; B, Cl : Real) return Counting.Result`

This gives the upper signal limit in expected events, solving
`CDF(N; S + B) / CDF(N; B) = 1 - Cl`. `N` is at most `Max_Count`, `B` is finite
in `[0, Max_Mean]`, and `Cl` is finite in `(0, 1)`, checked in that order.
A background CDF below the smallest normal value or a failed root search gives
`No_Value`. Read `Value` after `Success`, otherwise read `Fault`.

The measured overload `Uncertain.Cls_Upper_Limit (N, B, Cl, R)` takes `Measured`
inputs for `B` and `Cl`. It serves both the C `_u` and `_propagate` forms:
`R` is optional correlation, and the result includes `Gradient` in `[d/db, d/dcl]`
order, `Std_Dev` and `Note`. Inputs within two standard deviations of a range
edge give `Near_Limit`. Invalid deviations or correlation give a failed result.

### cls_expected_limits

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Ada call:** `Counting.Cls_Expected_Limits (B, Cl : Real) return Counting.Bands_Result`

This gives five upper signal limits in expected events at the background Poisson
quantiles `Phi(-2)`, `Phi(-1)`, `1/2`, `Phi(1)`, `Phi(2)`. The median is `Value (3)`.
`B` must be finite in `(0, Max_Mean]` and `Cl` finite in `(0, 1)`. A quantile count
above `Max_Count` or a failed upper-limit call gives `No_Value`.

The measured overload `Uncertain.Cls_Expected_Limits (B, Cl, R)` serves both the C
`_u` and `_propagate` forms, with optional correlation and gradients `[d/db, d/dcl]`.
On success, read each of the five `Items` only after its `Available` discriminant.
When changing `B` by two standard deviations crosses a quantile step, that band
is unavailable if the limit jump exceeds one percent of the larger side's
uncertainty. Otherwise that side's uncertainty is inflated by the jump and the
band has `Near_Limit` for `b`. Other bands remain available.

### cls_values

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

**Ada call:** `Counting.Cls_Values (N : Natural; S, B : Real) return Counting.Triple_Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- The sum `s + b` must also be at most 10,000,000.

**Result:** Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or `CLb` is too small for the type (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`. A triple result has `Value (1)`, `Value (2)` and `Value (3)`.

**Example:**

```ada
R : constant Counting.Triple_Result := Counting.Cls_Values (3, 2.3, 1.0);
```

### Functions not in Ada yet

Not in this language: cls_upper_limit, cls_expected_limits, onoff_profile_b_batch, batch_kernel

The two CLs functions `cls_upper_limit` and `cls_expected_limits` solve for a limit with a root search and have no Ada form. The two batch functions need arrays of Rust data and have no Ada form.

### beta_cdf

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Ada call:** `Beta.Beta_Cdf (X, A, B : Real) return Beta.Result`

**Inputs:**
- `x`: a number from 0 to 1.
- `a`, `b`: the shape. Finite numbers above 0, at most 2,000,000.

**Result:** A probability from 0 to 1. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the continued fraction gives no value (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### beta_quantile

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Ada call:** `Beta.Beta_Quantile (P, A, B : Real) return Beta.Result`

**Inputs:**
- `p`: a probability above 0 and below 1.
- `a`, `b`: the shape. Finite numbers above 0, at most 2,000,000.

**Result:** A number above 0, at most 1. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is below the smallest normal number (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### fraction_interval_bayes

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Ada call:** `Fraction.Fraction_Interval_Bayes (K, N : Natural; Cl, Prior_A, Prior_B : Real) return Fraction.Interval_Result`

**Inputs:**
- `k`: the number of successes. A count, at most `n`.
- `n`: the number of trials. A count from 1 to 1,000,000.
- `cl`: the central confidence level. A finite number above 0 and below 1.
- `prior_a`, `prior_b`: the shape of the Beta prior. Finite numbers above 0, at most 1,000,000. Use 1 and 1 for a uniform prior.


**Result:** A record with `Low` and `High`, both from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bound is below the smallest normal number (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### fraction_median_bayes

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Ada call:** `Fraction.Fraction_Median_Bayes (K, N : Natural; Prior_A, Prior_B : Real) return Fraction.Result`

**Inputs:**
- `k`: the number of successes. A count, at most `n`.
- `n`: the number of trials. A count from 1 to 1,000,000.
- `prior_a`, `prior_b`: the shape of the Beta prior. Finite numbers above 0, at most 1,000,000. Use 1 and 1 for a uniform prior.


**Result:** A number from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is below the smallest normal number (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### fraction_interval_exact

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Ada call:** `Fraction.Fraction_Interval_Exact (K, N : Natural; Cl : Real) return Fraction.Interval_Result`

**Inputs:**
- `k`: the number of successes. A count, at most `n`.
- `n`: the number of trials. A count from 1 to 1,000,000.
- `cl`: the central confidence level. A finite number above 0 and below 1.


**Result:** A record with `Low` and `High`, both from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### fraction_interval_wilson

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Ada call:** `Fraction.Fraction_Interval_Wilson (K, N : Natural; Cl : Real) return Fraction.Interval_Result`

**Inputs:**
- `k`: the number of successes. A count, at most `n`.
- `n`: the number of trials. A count from 1 to 1,000,000.
- `cl`: the central confidence level. A finite number above 0 and below 1.


**Result:** A record with `Low` and `High`, both from 0 to 1.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### count_ratio_interval

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Ada call:** `Count_Ratio.Count_Ratio_Interval (A, B : Natural; Exposure_A, Exposure_B, Cl : Real; Method : Ratio_Method) return Count_Ratio.Ratio_Result`

**Inputs:**
- `a`, `b`: the two counts. `a + b` is 1 to 1,000,000. Both 0 is an error.
- `exposure_a`, `exposure_b`: the exposure of each count. Finite numbers above 0, in one unit.
- `cl`: the central confidence level. A finite number above 0 and below 1.
- `method`: a `Ratio_Method` record. `Kind` is `Exact`, `Wilson` or `Bayes`. `Prior_A` and `Prior_B` (above 0, at most 1,000,000) are read only for `Bayes`.

**Result:** A `Ratio_Limits` record with `Low` and, when the upper limit exists, `High`. The discriminant `Has_High` is `False` when the upper limit does not exist (`b = 0` with `Exact` or `Wilson`). Then the record has no `High`, so the absence is not a number. Test `Has_High` before you read `High`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bound is below the smallest normal number (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Count_Ratio.Ratio_Result :=
  Count_Ratio.Count_Ratio_Interval (5, 0, 1.0, 1.0, 0.9, (Kind => Count_Ratio.Exact, others => <>));
--  R.Success is True and R.Value.Has_High is False.
```

### hardness_ratio_interval

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Ada call:** `Count_Ratio.Hardness_Ratio_Interval (Hard, Soft : Natural; Exposure_Hard, Exposure_Soft, Cl : Real; Method : Ratio_Method) return Count_Ratio.Hardness_Result`

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` above.
- `exposure_hard`, `exposure_soft`, `cl`, `method`: as above.

**Result:** A record with `Low` and `High`, both from -1 to 1. A missing upper limit of the ratio gives `High` = 1, so this result always has both limits.

**It fails when:** as `count_ratio_interval`.

**Ada types:** as `count_ratio_interval`.

### cash

**In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

**Ada call:** `Cash.Cash (Counts : Count_Array; Model : Real_Array) return Cash.Result`

**Inputs:**
- `counts`: the counts in each bin. At least 1 bin, each 0 to 1,000,000.
- `model`: the expected count in each bin. Same length, each 0 to 10,000,000.

**Result:** A number. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has a zero model and a positive count (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### cstat

**In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

**Ada call:** `Cash.Cstat (Counts : Count_Array; Model : Real_Array) return Cash.Result`

**Inputs:**
- `counts`: the counts in each bin. At least 1 bin, each 0 to 1,000,000.
- `model`: the expected count in each bin. Same length, each 0 to 10,000,000.

**Result:** A number, 0 or more. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin has a zero model and a positive count (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### cstat_expected

**In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

**Ada call:** `Cash.Cstat_Expected (Model : Real_Array) return Cash.Moments_Result`

**Inputs:**
- `model`: the expected count in each bin. At least 1 bin, each above 0, at most 900,000.

**Result:** A record with `Mean` and `Variance`.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or the result is not finite (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

### wstat

**In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

**Ada call:** `Cash.Wstat (On_Counts, Off_Counts : Count_Array; Tau : Real; Model_Signal : Real_Array) return Cash.Result`

**Inputs:**
- `on_counts`, `off_counts`: the counts in the two regions. Same length, at least 1, each 0 to 1,000,000.
- `tau`: the control exposure divided by the signal exposure. Finite, above 0.
- `model_signal`: the expected signal per bin. Same length, each 0 or more.

**Result:** A number, 0 or more. No unit.

**It fails when:** an input is outside its allowed range or is not a finite number (`Error::InvalidInput`), or a bin gives no value (`Error::NoValue`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

## Numbers with an uncertainty

The child package `Ricemath_Phys_Stats.Uncertain` is generic over `Real`. It has same-name functions that take `Measured` inputs, in the same order as the plain call. Plain calls do not change: their signatures, errors, results and speed stay as they are.

| Plain call | Call with uncertainty |
| --- | --- |
| `Limits.Normal_Sf (2.0)` | `Unc.Normal_Sf (Unc.Measured'(Value => 2.0, Std_Dev => 0.1))` |
| `Asimov.Asimov_Discovery_Z (5.0, 2.0)` | `Unc.Asimov_Discovery_Z (Unc.Exact (5.0), Unc.Measured'(2.0, 0.3))` |

Each result is a record with `Success`. When it is `True`, read `Value`, `Std_Dev`, `Gradient` and `Note`. Read the note as text with `Unc.Image (R.Note)`. The text is empty when there is no note, or `near_limit: <input>` when an input is within two deviations of the edge of its range.

### Functions with an uncertainty form

Each function below has a same-name form in `Unc` (`Ricemath_Phys_Stats.Uncertain`). Counts stay exact; real inputs are `Measured`. The first column is the plain call and the second is the call with an uncertainty.

| Function | Plain call | Call with uncertainty |
| --- | --- | --- |
| `Normal_Sf` | `Normal.Normal_Sf (2.0)` | `Unc.Normal_Sf ((2.0, 0.1))` |
| `Normal_Cdf` | `Normal.Normal_Cdf (2.0)` | `Unc.Normal_Cdf ((2.0, 0.1))` |
| `Z_From_P` | `Normal.Z_From_P (0.05)` | `Unc.Z_From_P ((0.05, 0.005))` |
| `Asimov_Discovery_Z` | `Asimov.Asimov_Discovery_Z (5.0, 2.0)` | `Unc.Asimov_Discovery_Z ((5.0, 0.5), (2.0, 0.3))` |
| `Asimov_Discovery_Z_Unc` | `Asimov.Asimov_Discovery_Z_Unc (10.0, 100.0, 5.0)` | `Unc.Asimov_Discovery_Z_Unc ((10.0, 1.0), (100.0, 5.0), (5.0, 0.5))` |
| `Asimov_Exclusion_Z` | `Asimov.Asimov_Exclusion_Z (5.0, 2.0)` | `Unc.Asimov_Exclusion_Z ((5.0, 0.5), (2.0, 0.3))` |
| `Cls_From_Q` | `Asymptotic.Cls_From_Q (2.0, 6.0)` | `Unc.Cls_From_Q ((2.0, 0.1), (6.0, 0.1))` |
| `Cls_Upper_Limit` | `Counting.Cls_Upper_Limit (3, 2.0, 0.95)` | `Unc.Cls_Upper_Limit (3, (2.0, 0.1), (0.95, 0.01))` |
| `Cls_Expected_Limits` | `Counting.Cls_Expected_Limits (2.0, 0.95)` | `Unc.Cls_Expected_Limits ((2.0, 0.1), (0.95, 0.01))` |
| `Li_Ma_Z` | `Onoff.Li_Ma_Z (10, 20, 0.5)` | `Unc.Li_Ma_Z (10, 20, (0.5, 0.05))` |
| `Lower_Limit` | `Limits.Lower_Limit (3, 0.9)` | `Unc.Lower_Limit (3, (0.9, 0.01))` |
| `Upper_Limit` | `Limits.Upper_Limit (3, 0.9)` | `Unc.Upper_Limit (3, (0.9, 0.01))` |
| `Central_Interval` | `Limits.Central_Interval (4, 0.9)` | `Unc.Central_Interval (4, (0.9, 0.01))` |
| `Fc_Interval` | `Fc_Poisson.Fc_Interval (4, 3.0, 0.9, 0.01, 20.0)` | `Unc.Fc_Interval (4, (3.0, 0.1), (0.9, 0.0), (0.01, 0.0), (20.0, 0.0))` |
| `Poisson_Pmf` | `Poisson.Poisson_Pmf (3, 2.0)` | `Unc.Poisson_Pmf (3, (2.0, 0.2))` |
| `Poisson_Cdf` | `Poisson.Poisson_Cdf (3, 2.0)` | `Unc.Poisson_Cdf (3, (2.0, 0.2))` |
| `Poisson_Sf` | `Poisson.Poisson_Sf (3, 2.0)` | `Unc.Poisson_Sf (3, (2.0, 0.2))` |
| `Onoff_Profile_B` | `Onoff.Onoff_Profile_B (10, 20, 2.0, 1.0)` | `Unc.Onoff_Profile_B (10, 20, (2.0, 0.1), (1.0, 0.1))` |
| `Onoff_Q` | `Onoff.Onoff_Q (10, 20, 2.0, 1.0)` | `Unc.Onoff_Q (10, 20, (2.0, 0.1), (1.0, 0.1))` |
| `P_Value_From_Q` | `Asymptotic.P_Value_From_Q (9.0)` | `Unc.P_Value_From_Q ((9.0, 0.3))` |
| `P_Value_Q_Tilde` | `Asymptotic.P_Value_Q_Tilde (9.0, 2.0)` | `Unc.P_Value_Q_Tilde ((9.0, 0.3), (2.0, 0.2))` |
| `Discovery_P_Value` | `Counting.Discovery_P_Value (10, 3.0)` | `Unc.Discovery_P_Value (10, (3.0, 0.3))` |
| `Lr_Discovery_Z` | `Counting.Lr_Discovery_Z (10, 3.0)` | `Unc.Lr_Discovery_Z (10, (3.0, 0.3))` |
| `Sidak_P_Global` | `Lee.Sidak_P_Global (0.01, 5.0)` | `Unc.Sidak_P_Global ((0.01, 0.001), (5.0, 0.5))` |
| `Gross_Vitells_P_Global` | `Lee.Gross_Vitells_P_Global (9.0, 3.0, 1.0)` | `Unc.Gross_Vitells_P_Global ((9.0, 0.3), (3.0, 0.2), (1.0, 0.1))` |
| `Trials_Factor` | `Lee.Trials_Factor (9.0, 3.0, 1.0)` | `Unc.Trials_Factor ((9.0, 0.3), (3.0, 0.2), (1.0, 0.1))` |
| `Expected_Cls_Limit` | `Asymptotic.Expected_Cls_Limit (1.0, 0.95, 0.0)` | `Unc.Expected_Cls_Limit ((1.0, 0.1), (0.95, 0.01), (0.0, 0.0))` |

`Fc_Interval` has four real inputs and uses `Correlation_4` and `Pair_Result_4`; its ends are grid points, so each gradient is 0 and an end that jumps within 2 standard deviations is not available. Functions with three real inputs use `Measured_Result_3`, `Correlation_3` and `Gradient_Array_3`. The two-output functions (`P_Value_From_Q`, `P_Value_Q_Tilde`, `Discovery_P_Value`, `Central_Interval`) give a `Pair_Result`; read `Items (K)` when `Available` is `True`.

### exact

**Ada call:** `Unc.Exact (Value : Real) return Unc.Measured`

Makes an input with a deviation of 0.

### std_dev_of

**Ada call:** `Unc.Std_Dev_Of (G, U : Gradient_Array; R : Correlation := Identity) return Real`

Gives the standard deviation of the result from the gradient `G`, the deviations `U` and the correlation `R`. The default correlation is the identity matrix.

## Example

The program below is in `ada/examples/doc_example.adb`, with a main program in `ada/examples/example.adb`. It computes the median discovery significance, a classical upper limit, a discovery p-value, a Wilson interval of a fraction, a binomial on/off significance, a Feldman-Cousins interval and one error.

<!-- example-code -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asimov;
with Ricemath_Phys_Stats.Counting;
with Ricemath_Phys_Stats.Fraction;
with Ricemath_Phys_Stats.Limits;
with Ricemath_Phys_Stats.Normal;
with Ricemath_Phys_Stats.Z_Bi_Fc_Gauss;

package body Doc_Example is

   package Asimov is new Ricemath_Phys_Stats.Asimov (Long_Float);
   package Counting is new Ricemath_Phys_Stats.Counting (Long_Float);
   package Fraction is new Ricemath_Phys_Stats.Fraction (Long_Float);
   package Limits is new Ricemath_Phys_Stats.Limits (Long_Float);
   package Normal is new Ricemath_Phys_Stats.Normal (Long_Float);
   package Zbi is new Ricemath_Phys_Stats.Z_Bi_Fc_Gauss (Long_Float);

   LF : constant Character := ASCII.LF;

   function Num (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Num;

   function Run return String is
      Z    : constant Asimov.Result := Asimov.Asimov_Discovery_Z (5.0, 2.0);
      U    : constant Limits.Result := Limits.Upper_Limit (3, 0.9);
      D    : constant Counting.Pair_Result :=
        Counting.Discovery_P_Value (10, 3.0);
      F    : constant Fraction.Interval_Result :=
        Fraction.Fraction_Interval_Wilson (0, 5, 0.683);
      B    : constant Zbi.Result := Zbi.Onoff_Z_Bi (10, 3, 0.5);
      G    : constant Zbi.Pair_Result := Zbi.Fc_Gauss_Interval (1.0, 0.9);
      Bad  : constant Normal.Result := Normal.Z_From_P (1.5);
      Text : constant String :=
        (if Z.Success then "Z = " & Num (Z.Value) & LF else "")
        & (if U.Success then "upper limit = " & Num (U.Value) & LF else "")
        & (if D.Success
           then "p = " & Num (D.Value (1)) & ", Z = " & Num (D.Value (2)) & LF
           else "")
        & (if F.Success
           then
             "fraction interval = "
             & Num (F.Value.Low)
             & " to "
             & Num (F.Value.High)
             & LF
           else "")
        & (if B.Success then "binomial Z = " & Num (B.Value) & LF else "")
        & (if G.Success
           then
             "Feldman-Cousins interval = "
             & Num (G.Value (1))
             & " to "
             & Num (G.Value (2))
             & LF
           else "");
   begin
      if Bad.Success then
         return Text;
      end if;
      return Text & "error: " & Ricemath_Phys_Stats.Display (Bad.Fault) & LF;
   end Run;

end Doc_Example;
```

The program prints this text:

<!-- example-output -->
```text
Z = 2.745666
upper limit = 6.680783
p = 0.001102, Z = 3.061138
fraction interval = 0.000000 to 0.166845
binomial Z = 0.460931
Feldman-Cousins interval = 0.000000 to 2.644854
error: invalid input p: must be at least the smallest normal value and below 1

```

A test in `ada/tests` keeps this code and this output equal to the files. Build and run it from the repository root with:

```sh
gprbuild -P ada/examples/ricemath_phys_stats_examples.gpr
```

## More on numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

Newest first. These are the changes that an Ada user can see.

- **Unreleased.** If the registry does not have this version, build it from a clone, as the Install section shows.
- **Unreleased.** This page has a section for each function.
- **Unreleased.** The Ada package has `onoff_p_bi`, `onoff_z_bi`, `fc_gauss_acceptance`, `fc_gauss_interval` and `fc_gauss_interval_sigma`.

The full list for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

## Licence

MIT or Apache-2.0, at your option.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.


<!-- user-page -->

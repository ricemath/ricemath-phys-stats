# Ada package ricemath_phys_stats

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> 0a11706cb6bfa962d875779d5b825888019f7a12

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the significance of a count, the limits on a signal and the intervals for a mean.

The Ada package is a native Ada 2022 port of the Rust crate. It needs no other library and no C code. Each function takes numbers and counts, and returns a result record. A result record holds a value or an error: the library raises no exception for bad input.

## Install

With Alire, add the crate to your project:

```sh
alr with ricemath_phys_stats
```

From a clone of the repository, add the project file to your own project file:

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

**In plain words:** Tells you how likely it is to count more than `n` events when you expect `mu`. You need it to judge a count against a known average.

**Ada call:** `Poisson.Poisson_Sf (N : Natural; Mu : Real) return Poisson.Result`

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of more than `n` events, from 0 to 1.

**It fails when:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`Error::InvalidInput`).

**Ada types:** counts are `Natural`; the other inputs are `Real`. Read the result as a record with `Success`, then `Value` or `Fault`.

**Example:**

```ada
R : constant Poisson.Result := Poisson.Poisson_Sf (3, 2.5);
```

### Functions not in Ada yet

Not in this language: cls_values, cls_upper_limit, cls_expected_limits, onoff_profile_b_batch, batch_kernel

The three CLs functions are not ported to Ada yet. The two batch functions need arrays of Rust data and have no Ada form.

## Example

The program below is in `ada/examples/doc_example.adb`, with a main program in `ada/examples/example.adb`. It computes the median discovery significance, a classical upper limit, a discovery p-value and one error.

<!-- example-code -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Phys_Stats;
with Ricemath_Phys_Stats.Asimov;
with Ricemath_Phys_Stats.Counting;
with Ricemath_Phys_Stats.Limits;
with Ricemath_Phys_Stats.Normal;

package body Doc_Example is

   package Asimov is new Ricemath_Phys_Stats.Asimov (Long_Float);
   package Counting is new Ricemath_Phys_Stats.Counting (Long_Float);
   package Limits is new Ricemath_Phys_Stats.Limits (Long_Float);
   package Normal is new Ricemath_Phys_Stats.Normal (Long_Float);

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
      Bad  : constant Normal.Result := Normal.Z_From_P (1.5);
      Text : constant String :=
        (if Z.Success then "Z = " & Num (Z.Value) & LF else "")
        & (if U.Success then "upper limit = " & Num (U.Value) & LF else "")
        & (if D.Success
           then "p = " & Num (D.Value (1)) & ", Z = " & Num (D.Value (2)) & LF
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
error: invalid input p: must be at least the smallest normal value and below 1
```

A test in `ada/tests` keeps this code and this output equal to the files. Build and run it from the repository root with:

```sh
gprbuild -P ada/examples/ricemath_phys_stats_examples.gpr
```

## Release notes

Newest first. These are the changes that an Ada user can see.

- **Unreleased.** The Ada package is in this repository. It is not on the Alire index yet. Build it from a clone, as the Install section shows.
- **Unreleased.** This page has a section for each function.

The full list for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

## Licence

MIT or Apache-2.0, at your option.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.


<!-- user-page -->

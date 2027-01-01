# physstats, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events and
want to know if the count is only chance. The library gives you the probability of the
count, the strength of the evidence, and limits on the signal that your data still allows.
The COBOL files call the C library of the same project with `CALL`. They work with
GnuCOBOL 3 or later.

[Source folder](https://github.com/ricemath/ricemath-phys-stats/tree/main/cobol)

## How to install

You need `cobc` (GnuCOBOL 3 or later), a C compiler and Rust (`cargo`), on Linux.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-phys-stats
cd ricemath-phys-stats
cargo build --release -p ricemath-phys-stats-capi
```

2. Copy the folder `cobol/copybooks` next to your program. It holds two copybooks:
   `RMPHYS-STATUS.cpy` (the status codes) and `RMPHYS-DETAIL.cpy` (the error detail).
   Add `COPY` lines for them to your program.

3. Compile with `-free -fstatic-call` and link the C library:

```sh
LIB="$PWD/target/release"
cobc -x -free -fstatic-call -I cobol/copybooks my-program.cob -o my-program \
  -L "$LIB" -lricemath_phys_stats_capi -Q "-Wl,-rpath,$LIB"
```

`-fstatic-call` makes each `CALL "..."` a direct call into the linked library. The static
library `libricemath_phys_stats_capi.a` also works: name it instead of `-l`, and add
`-Q -ldl -Q -lpthread -Q -lm`.

## A complete example

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "RMPHYS-STATUS.cpy".
       COPY "RMPHYS-DETAIL.cpy".
       01 SIGNAL-COUNT COMP-2 VALUE 10.
       01 BACKGROUND COMP-2 VALUE 100.
       01 BAD-BACKGROUND COMP-2 VALUE -1.
       01 Z COMP-2.
       01 Z-SHOWN PIC 9.999999.
       01 RC BINARY-LONG.
       01 KIND-PTR USAGE POINTER.
       01 FIELD-NAME PIC X(32).
       01 REASON-TEXT PIC X(128).
       LINKAGE SECTION.
       01 C-TEXT PIC X(32).
       PROCEDURE DIVISION.
      *> 10 expected signal events on 100 expected background events.
           CALL "rm_physstats_asimov_discovery_z"
               USING BY VALUE SIGNAL-COUNT BY VALUE BACKGROUND
                   BY REFERENCE Z BY REFERENCE RM-DETAIL
               RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "asimov_discovery_z failed"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           COMPUTE Z-SHOWN ROUNDED = Z
           DISPLAY "z = " Z-SHOWN
      *> A negative background is rejected: a status comes back and the
      *> program goes on.
           CALL "rm_physstats_asimov_discovery_z"
               USING BY VALUE SIGNAL-COUNT BY VALUE BAD-BACKGROUND
                   BY REFERENCE Z BY REFERENCE RM-DETAIL
               RETURNING RC
           CALL "rm_physstats_error_kind_name" USING BY VALUE RC
               RETURNING KIND-PTR
           SET ADDRESS OF C-TEXT TO KIND-PTR
           UNSTRING C-TEXT DELIMITED BY X"00" INTO FIELD-NAME
           DISPLAY FUNCTION TRIM(FIELD-NAME) " " WITH NO ADVANCING
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO FIELD-NAME
           UNSTRING RM-DETAIL-REASON DELIMITED BY X"00" INTO REASON-TEXT
           DISPLAY FUNCTION TRIM(FIELD-NAME) ": "
               FUNCTION TRIM(REASON-TEXT)
           STOP RUN
           .
```

It prints:

<!-- expected output of cobol/example/example.cob -->
```text
z = 0.983992
invalid_input b: must be above 0
```

The file is `cobol/example/example.cob`. To run it from the repository folder:

```sh
LIB="$PWD/target/release"
cobc -x -free -fstatic-call -I cobol/copybooks cobol/example/example.cob -o example \
  -L "$LIB" -lricemath_phys_stats_capi -Q "-Wl,-rpath,$LIB"
./example
```

## How to read an error

Each function returns a status code. `RM-OK` (zero) means success. A bad value does not
stop your program, and the output keeps the value it had before.

- The code is the kind plus 256 times the place of the bad argument (1 for the first
  argument). Call `rm_physstats_error_kind` with the code to get the kind alone:
  `RM-INVALID-INPUT` (a value is not allowed), `RM-NO-VALUE` (there is no result for
  these values), `RM-NULL-POINTER`, `RM-PANIC` or `RM-UNKNOWN-ERROR`.
- `rm_physstats_error_kind_name` gives the kind as text. It returns a pointer to a text
  that ends with a zero byte. Use `SET ADDRESS OF` to read it, as in the example.
- Pass `RM-DETAIL` as the last argument to learn more. `RM-DETAIL-FIELD` names the bad
  argument and `RM-DETAIL-REASON` says why. Both end with a zero byte. To call without
  detail, pass a null pointer: `BY VALUE NULL-PTR`, where `NULL-PTR` is a
  `USAGE POINTER VALUE NULL` item.

## Types

| In C | In COBOL | How to pass |
| --- | --- | --- |
| `double` | `COMP-2` | `BY VALUE` for an input, `BY REFERENCE` for the result |
| `float` | `COMP-1` | see below |
| `uint32_t` | `BINARY-LONG UNSIGNED` | `BY VALUE` for an input, `BY REFERENCE` for the result |
| `int32_t` status | `BINARY-LONG` | `RETURNING` |

Each function has two forms: all reals `double`, or all reals `float` (the name ends in
`_f32`). A result with more than one value is a table: `01 OUT-G. 05 OUT COMP-2 OCCURS 5.`
and you pass the group `OUT-G`. The `_f32` functions use `COMP-1` items for the result.

GnuCOBOL 3.2 widens a `COMP-1` that you pass `BY VALUE` to a double, and the C function
then reads the wrong number. For an input of a `_f32` function, keep the float in the first
four bytes of an eight-byte item and pass that item as `COMP-2`:

```cobol
       01 FARG.
          05 FV COMP-1.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FD REDEFINES FARG COMP-2.
```

Move the number to `FV`, then pass `BY VALUE FD`. This works on the usual 64-bit Linux
machines, where a float argument is the low four bytes of the register. `rm_physstats_version`
gives the version of the C library, as a pointer to text.

No function of this library takes a callback. Every function can be called from COBOL this
way, so the list of functions that cannot be called is empty.

Pass the program text in free format (`-free`). In fixed format, the text after column 72 is
lost, and a long `CALL` loses its last arguments without a warning.

## Functions


### asimov_discovery_z

`CALL "rm_physstats_asimov_discovery_z" USING BY VALUE s BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected discovery significance, in standard deviations.

`out` is one value.

### asimov_discovery_z_unc

`CALL "rm_physstats_asimov_discovery_z_unc" USING BY VALUE s BY VALUE b BY VALUE sigma_b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.
- `sigma_b`: the uncertainty of the background count. No unit. A finite number, 0 or more.

**Result:** The expected discovery significance, in standard deviations.

`out` is one value.

### asimov_exclusion_z

`CALL "rm_physstats_asimov_exclusion_z" USING BY VALUE s BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

**Inputs:**
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. No unit. A finite number above 0.

**Result:** The expected exclusion significance, in standard deviations.

`out` is one value.

### normal_sf

`CALL "rm_physstats_normal_sf" USING BY VALUE z BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN (not a number).

**Result:** The upper-tail probability, from 0 to 1.

`out` is one value.

### normal_cdf

`CALL "rm_physstats_normal_cdf" USING BY VALUE z BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

**Inputs:**
- `z`: the distance from the middle, in standard deviations. Any number that is not NaN.

**Result:** The lower-tail probability, from 0 to 1.

`out` is one value.

### z_from_p

`CALL "rm_physstats_z_from_p" USING BY VALUE p BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

**Inputs:**
- `p`: the p-value (a probability). No unit. At least the smallest normal number of the type, and below 1.

**Result:** The significance `z`, in standard deviations.

`out` is one value.

### p_value_from_q

`CALL "rm_physstats_p_value_from_q" USING BY VALUE q BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

`out` has 2 elements.

### p_value_q_tilde

`CALL "rm_physstats_p_value_q_tilde" USING BY VALUE q BY VALUE mu_over_sigma BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

**Inputs:**
- `q`: the test statistic. No unit. A finite number, 0 or more.
- `mu_over_sigma`: the tested signal divided by its spread. No unit. A finite number above 0.

**Result:** A pair `[p, z]`: the p-value and the significance in standard deviations.

`out` has 2 elements.

### cls_from_q

`CALL "rm_physstats_cls_from_q" USING BY VALUE q BY VALUE q_asimov BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

**Inputs:**
- `q`: the test statistic of the data. A finite number, 0 or more.
- `q_asimov`: the test statistic of the Asimov data. A finite number, 0 or more.

**Result:** CLs, a number from 0 to 1.

`out` is one value.

### expected_cls_limit

`CALL "rm_physstats_expected_cls_limit" USING BY VALUE sigma BY VALUE cl BY VALUE n_sigma BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

**Inputs:**
- `sigma`: the spread of the signal estimate. A finite number above 0.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `n_sigma`: the band, in standard deviations from the median (0 is the median). A finite number.

**Result:** The expected limit, in the unit of `sigma`.

`out` is one value.

### gross_vitells_p_global

`CALL "rm_physstats_gross_vitells_p_global" USING BY VALUE q BY VALUE n_ref BY VALUE q_ref BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The global p-value bound. It is not cut at 1.

`out` is one value.

### trials_factor

`CALL "rm_physstats_trials_factor" USING BY VALUE q BY VALUE n_ref BY VALUE q_ref BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

**Inputs:**
- `q`: the test statistic of the peak. A finite number, 0 or more.
- `n_ref`: the expected number of up-crossings at the level `q_ref`. A finite number, 0 or more.
- `q_ref`: the reference level. A finite number, 0 or more.

**Result:** The ratio of the global p-value to the local p-value.

`out` is one value.

### sidak_p_global

`CALL "rm_physstats_sidak_p_global" USING BY VALUE p_local BY VALUE trials BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

**Inputs:**
- `p_local`: the local p-value. A finite number from 0 to 1.
- `trials`: the number of independent trials. A finite number, 1 or more.

**Result:** The global p-value, from 0 to 1.

`out` is one value.

### li_ma_z

`CALL "rm_physstats_li_ma_z" USING BY VALUE n_on BY VALUE n_off BY VALUE alpha BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `alpha`: the ratio of the exposure of the signal region to that of the control region. A finite number above 0.

**Result:** The significance in standard deviations. It is 0 when both counts are 0.

`out` is one value.

### onoff_profile_b

`CALL "rm_physstats_onoff_profile_b" USING BY VALUE n_on BY VALUE n_off BY VALUE tau BY VALUE s BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the fixed signal count. No unit. A finite number, 0 or more.

**Result:** The fitted background in the signal region, as an expected count.

`out` is one value.

### onoff_q

`CALL "rm_physstats_onoff_q" USING BY VALUE n_on BY VALUE n_off BY VALUE tau BY VALUE s BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.
- `s`: the signal count to test. No unit. A finite number, 0 or more.

**Result:** The test statistic `q`, 0 or more.

`out` is one value.

### poisson_pmf

`CALL "rm_physstats_poisson_pmf" USING BY VALUE n BY VALUE mu BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of exactly `n` events, from 0 to 1.

`out` is one value.

### poisson_cdf

`CALL "rm_physstats_poisson_cdf" USING BY VALUE n BY VALUE mu BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or fewer, from 0 to 1.

`out` is one value.

### poisson_sf

`CALL "rm_physstats_poisson_sf" USING BY VALUE n BY VALUE mu BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `mu`: the expected number of events. An expected count (no unit). A finite number from 0 to 10,000,000.

**Result:** The probability of `n` events or more, from 0 to 1.

`out` is one value.

### cls_values

`CALL "rm_physstats_cls_values" USING BY VALUE n BY VALUE s BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `s`: the expected signal count. No unit. A finite number, 0 or more.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- The sum `s + b` must also be at most 10,000,000.

**Result:** Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.

`out` has 3 elements.

### cls_upper_limit

`CALL "rm_physstats_cls_upper_limit" USING BY VALUE n BY VALUE b BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the signal, as an expected count.

`out` is one value.

### cls_expected_limits

`CALL "rm_physstats_cls_expected_limits" USING BY VALUE b BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.

`out` has 5 elements.

### discovery_p_value

`CALL "rm_physstats_discovery_p_value" USING BY VALUE n BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

**Inputs:**
- `n`: the number of events you counted. A whole number, 1 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.

`out` has 2 elements.

### lr_discovery_z

`CALL "rm_physstats_lr_discovery_z" USING BY VALUE n BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.

**Result:** The significance in standard deviations. It is negative when `n` is below `b`.

`out` is one value.

### discovery_count

`CALL "rm_physstats_discovery_count" USING BY VALUE b BY VALUE z BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

**Inputs:**
- `b`: the expected background count. No unit. A finite number above 0, up to 10,000,000.
- `z`: the significance you want, in standard deviations. A finite number above 0.

**Result:** The smallest whole count that reaches the significance.

`out` is one value. It is an integer.

### fc_acceptance

`CALL "rm_physstats_fc_acceptance" USING BY VALUE mu BY VALUE b BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

**Inputs:**
- `mu`: the signal mean you test. An expected count (no unit). A finite number from 0 to 10,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of whole counts. Counts between them are accepted.

`out` has 2 elements. It is an integer.

### fc_interval

`CALL "rm_physstats_fc_interval" USING BY VALUE n BY VALUE b BY VALUE cl BY VALUE step BY VALUE mu_max BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `b`: the expected background count. An expected count (no unit). A finite number from 0 to 10,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.
- `step`: the spacing of the signal values to try. A finite number above 0.
- `mu_max`: the largest signal value to try. A finite number, 0 or more. `mu_max / step` must be at most 1,000,000.

**Result:** A pair `[low, high]` of signal values on the grid.

`out` has 2 elements.

### upper_limit

`CALL "rm_physstats_upper_limit" USING BY VALUE n BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The upper limit of the mean, as an expected count.

`out` is one value.

### lower_limit

`CALL "rm_physstats_lower_limit" USING BY VALUE n BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** The lower limit of the mean, as an expected count. It is 0 when `n` is 0.

`out` is one value.

### central_interval

`CALL "rm_physstats_central_interval" USING BY VALUE n BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

**Inputs:**
- `n`: the number of events you counted. A whole number, 0 to 1,000,000.
- `cl`: the confidence level, as a fraction (0.9 means 90 percent). A finite number above 0 and below 1.

**Result:** A pair `[low, high]` of expected counts.

`out` has 2 elements.

### beta_cdf

`CALL "rm_physstats_beta_cdf" USING BY VALUE x BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

**Inputs:**
- `x`: a number from 0 to 1.
- `a`: the first shape, finite, above 0, at most 2,000,000.
- `b`: the second shape, finite, above 0, at most 2,000,000.

**Result:** The regularized incomplete beta function, a number from 0 to 1. No unit.

`out` is one value.

### beta_quantile

`CALL "rm_physstats_beta_quantile" USING BY VALUE p BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

**Inputs:**
- `p`: a probability, above 0 and below 1.
- `a`: the first shape, above 0, at most 2,000,000.
- `b`: the second shape, above 0, at most 2,000,000.

**Result:** The smallest `x` of the float type with `beta_cdf(x, a, b) >= p`. No unit.

`out` is one value.

### fraction_interval_bayes

`CALL "rm_physstats_fraction_interval_bayes" USING BY VALUE k BY VALUE n BY VALUE cl BY VALUE prior_a BY VALUE prior_b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. 1 and 1 is the uniform prior; 0.5 and 0.5 is the Jeffreys prior.

**Result:** `[low, high]`, two numbers from 0 to 1.

`out` has 2 elements.

### fraction_median_bayes

`CALL "rm_physstats_fraction_median_bayes" USING BY VALUE k BY VALUE n BY VALUE prior_a BY VALUE prior_b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `prior_a`, `prior_b`: the prior shapes, above 0, at most 1,000,000. There is no default.

**Result:** The median, a number from 0 to 1.

`out` is one value.

### fraction_interval_exact

`CALL "rm_physstats_fraction_interval_exact" USING BY VALUE k BY VALUE n BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1. `low` is 0 for `k = 0` and `high` is 1 for `k = n`.

`out` has 2 elements.

### fraction_interval_wilson

`CALL "rm_physstats_fraction_interval_wilson" USING BY VALUE k BY VALUE n BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

**Inputs:**
- `k`: the number of successes. A whole number, 0 to `n`.
- `n`: the number of trials. A whole number, 1 to 1,000,000.
- `cl`: the central confidence level, above 0 and below 1. There is no default.

**Result:** `[low, high]`, two numbers from 0 to 1.

`out` has 2 elements.

The four functions on arrays (`cash`, `cstat`, `cstat_expected`, `wstat`) are not in COBOL: a COBOL program has no array argument that a C call can take with its length, so the dispatch and the examples do not offer them.

### onoff_p_bi

`CALL "rm_physstats_onoff_p_bi" USING BY VALUE n_on BY VALUE n_off BY VALUE tau BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 0 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the p-value in 0 to 1. For `n_on = 0` it is 1.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or the incomplete beta function has no value (`Error::NoValue`).

**Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

`out` is one value.

### onoff_z_bi

`CALL "rm_physstats_onoff_z_bi" USING BY VALUE n_on BY VALUE n_off BY VALUE tau BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

**Inputs:**
- `n_on`: the count in the signal region. A whole number, 1 to 1,000,000.
- `n_off`: the count in the control region. A whole number, 0 to 1,000,000.
- `tau`: the ratio of the control exposure to the signal exposure. A finite number above 0.

**Result:** type `T`, the significance in standard deviations. It is negative when the p-value is above 1/2.

**It fails when:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`Error::NoValue`).

**Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

`out` is one value.

### fc_gauss_acceptance

`CALL "rm_physstats_fc_gauss_acceptance" USING BY VALUE m BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

**Inputs:**
- `m`: the true mean. A finite number, 0 or more.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.

**It fails when:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).

**Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

`out` has 2 elements.

### fc_gauss_interval

`CALL "rm_physstats_fc_gauss_interval" USING BY VALUE x BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.

**It fails when:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).

**Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

`out` has 2 elements.

### fc_gauss_interval_sigma

`CALL "rm_physstats_fc_gauss_interval_sigma" USING BY VALUE x BY VALUE sigma BY VALUE cl BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

**Inputs:**
- `x`: the measured value. A finite number of any sign.
- `sigma`: the standard deviation of the measurement. A finite number above 0.
- `cl`: the confidence level. A finite number above 0 and below 1.

**Result:** a pair `[lo, hi]` of the same type, in the unit of `x`.

**It fails when:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).

**Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

`out` has 2 elements.

### count_ratio_interval

`CALL "rm_physstats_count_ratio_interval" USING BY VALUE a BY VALUE b BY VALUE exposure_a BY VALUE exposure_b BY VALUE cl BY VALUE method BY VALUE prior_a BY VALUE prior_b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Inputs:**
- `a`, `b`: the two counts. Whole numbers; `a + b` is 1 to 1,000,000. Both 0 is an error.
- `exposure_a`, `exposure_b`: the exposure of each count. Finite numbers above 0, in one unit.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `method`: 0 for exact, 1 for Wilson, 2 for Bayes (Perl also takes `exact`, `wilson`, `bayes`). `prior_a` and `prior_b` are the Bayes prior parameters, above 0.

**Result:** `(low, high)`. A limit that does not exist gives the status `RM-ABSENT-LIMIT` (6) in `code`, and the upper value is NaN, not a number that looks real. Test `code` before you use `out`.

`out` has 2 values.

### hardness_ratio_interval

`CALL "rm_physstats_hardness_ratio_interval" USING BY VALUE hard BY VALUE soft BY VALUE exposure_hard BY VALUE exposure_soft BY VALUE cl BY VALUE method BY VALUE prior_a BY VALUE prior_b BY REFERENCE out BY REFERENCE detail RETURNING code`

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` of `count_ratio_interval`.
- `exposure_hard`, `exposure_soft`, `cl`, `method`, `prior_a`, `prior_b`: as above.

**Result:** `[low, high]`, two numbers from -1 to 1. No hardness limit is absent: when the rate ratio has no upper limit, the upper value is 1 and `code` is 0.

`out` has 2 values.

Not in this language: batch_kernel, onoff_profile_b_batch, cash, cstat, cstat_expected, wstat

## Optional: inputs that are known only to a range

The calls above do not change. Every plain call keeps its arguments, its status codes and
its result. This section is for the case where an input has a standard deviation and you want
the standard deviation of the result too.

Two more copybooks hold the optional calls: `RMPHYS-UNCERTAIN-DATA.cpy` (put it in
`WORKING-STORAGE` after `RMPHYS-DETAIL.cpy`) and `RMPHYS-UNCERTAIN.cpy` (put it in the
procedure division). Each function has one paragraph, `RM-U-<NAME>` (for example
`RM-U-NORMAL-SF`) and `RM-U-<NAME>-32` for 32-bit floats. A paragraph calls the C function
`rm_phys_stats_<name>_propagate`. The arrays go by reference, in plain argument order, real
inputs only:

- `RM-U-N` and `RM-U-N-OFF` hold the counts of a function (a count has no standard deviation).
- `RM-U-VALUE (i)` and `RM-U-STD-DEV (i)` hold the value and the standard deviation of real input `i`.
  A standard deviation of 0 means the input is exact.
- `RM-U-HAS-CORR` is 0 for independent inputs. Set it to 1 and fill `RM-U-CORR` (row-major,
  one row per real input) for correlated inputs.
- After the call, `RM-U-RC` is the status, `RM-U-OUT-VALUE (k)`, `RM-U-OUT-STD-DEV (k)` and
  `RM-U-OUT-NOTE (k)` hold output `k`, and `RM-U-GRAD` holds the gradient (row-major,
  one row per output). A failed call leaves the output unchanged and fills `RM-DETAIL`.
- A note is zero when there is no warning. Move it to `RM-U-NOTE-IN` and `PERFORM
  RM-U-NOTE-TEXT-OF`: `RM-U-NOTE-TEXT` is the text and `RM-U-NOTE-INPUT` is the real input
  that caused it. The text `near_limit` means the result is valid but an input is within two
  standard deviations of a limit or a corner.

The file `cobol/example/uncertain.cob` shows independent, correlated and exact inputs, a note
and a rejected standard deviation. Compile it as shown above.

<!-- expected output of cobol/example/uncertain.cob -->
```text
value  0.983992 std_dev  0.107952 gradient  0.096861
value  0.983992 std_dev  0.083887 gradient  0.096861
value  0.983992 std_dev  0.000000 gradient  0.096861
value  2.326348 std_dev  0.750409 gradient -7.520436
note input 1: near_limit: input 1 is within two standard deviations of a limit
failed on std_dev
```

## Numbers with an uncertainty

Read the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) when an input is a measured number with a standard deviation (`std_dev`). Plain calls do not change.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

### 0.1.0

First COBOL files: copybooks for the status codes and the error detail, and every function
of the C library, in both precisions, with tests and an example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

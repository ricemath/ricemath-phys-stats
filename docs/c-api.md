# C API (ricemath-phys-stats), for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. It does this in Rust, and in other languages through the same code.

The C library `ricemath-phys-stats-capi` gives you the 30 functions of the library as 60 C functions: one for `double` and one for `float` (the `_f32` twin). It has three more small helper functions. The library has no formulas of its own: it calls the Rust code. A good result has the same bits as the Rust result of the same precision.

## Install

```sh
cargo add ricemath-phys-stats-capi@0.1.2
```

If the registry does not have this version, build the C library from a checkout.

- **Versions:** a Rust toolchain (version 1.85 or later) and a C99 compiler. The header also works in C++ (C++11 or later, with C linkage).
- **Platforms:** the commands below are for Linux. This is the system that the project tests. On other systems the file extensions of shared libraries and the link libraries are different.
- **Import line:**

```c
#include "ricemath_physstats.h"
```

The header is `capi/include/ricemath_physstats.h`. Keep the header and the library from the same build together.

From the root of the checkout:

```sh
cargo build --release -p ricemath-phys-stats-capi
```

This makes `target/release/libricemath_phys_stats_capi.a` (static) and `target/release/libricemath_phys_stats_capi.so` (shared). Link a program `main.c` with the static library:

```sh
cc -std=c99 -I capi/include main.c \
  target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o main
```

Or link with the shared library. The library names itself by its file name (SONAME on Linux, install name `@rpath/...` on macOS), so a program finds it through the `-rpath` below or a standard folder of the loader, not through the build folder.

Or link with the shared library, and save its directory for the loader:

```sh
cc -std=c99 -I capi/include main.c \
  -L target/release -lricemath_phys_stats_capi \
  -Wl,-rpath,"$PWD/target/release" -o main
```

## Quick start

### A result

```c
#include "ricemath_physstats.h"
#include <stdio.h>

int main(void)
{
    double out = 0.0;
    int32_t code = rm_physstats_normal_sf(3.0, &out, NULL);
    if (code != RM_PHYSSTATS_OK) {
        return 1;
    }
    printf("normal_sf(3) = %.15g\n", out);
    return 0;
}
```

```text
normal_sf(3) = 0.00134989803163009
```

### An error

The last argument can be a `RmPhysstatsErrorDetail`. Pass `NULL` when you do not need the detail.

```c
#include "ricemath_physstats.h"
#include <stdio.h>

int main(void)
{
    double out = 0.0;
    RmPhysstatsErrorDetail detail;
    int32_t code = rm_physstats_asimov_discovery_z(10.0, 0.0, &out, &detail);
    if (code != RM_PHYSSTATS_OK) {
        printf("code=%d kind=%s input=%s reason=%s\n", code,
               rm_physstats_error_kind_name(code), detail.field, detail.reason);
        return 0;
    }
    return 1;
}
```

```text
code=513 kind=invalid_input input=b reason=must be above 0
```

## Optional uncertainty calls

The optional header `ricemath_phys_stats_uncertain.h` adds four calls for each of the 21 numerical functions that have one real output and only real inputs besides counts: `rm_phys_stats_<name>_u`, `rm_phys_stats_<name>_f32_u`, `rm_phys_stats_<name>_propagate` and `rm_phys_stats_<name>_f32_propagate`. The plain functions and the plain header do not change. Counts come first, as in the plain call. The `_u` call takes one `rm_measured` (value and `std_dev`) for each real input, then `rm_measured_out *out` and the optional `detail`. The `_propagate` call takes `value[]`, `std_dev[]`, an optional row-major `corr` (NULL means independent inputs), `out`, an optional `out_grad` (the full gradient, also for exact inputs) and the optional `detail`. A call writes no caller memory except `detail` when it fails. A bad `std_dev` returns kind 6 with the field `std_dev`; a bad `corr` returns kind 7; a lost output returns kind 8. When the two-standard-deviation interval of a real input leaves its range or is near a corner, the status is 0, the result is complete and `out->note` is `RM_PHYS_STATS_NOTE_NEAR_LIMIT + 256 * k` for the input `k` (one-based among the real inputs). `rm_phys_stats_note_text` decodes a note.

## Functions

Each numerical function returns an `int32_t` status. Its last two arguments are the output pointer and the optional `RmPhysstatsErrorDetail *detail`. The `double` function has the name `rm_physstats_<name>`. The `float` twin has the suffix `_f32`. Counts are `uint32_t` in both. Each section describes both functions.

| Rust name (section) | C function | `_f32` twin |
|---|---|---|
| [`asimov_discovery_z`](#asimov_discovery_z) | `rm_physstats_asimov_discovery_z` | `rm_physstats_asimov_discovery_z_f32` |
| [`asimov_discovery_z_unc`](#asimov_discovery_z_unc) | `rm_physstats_asimov_discovery_z_unc` | `rm_physstats_asimov_discovery_z_unc_f32` |
| [`asimov_exclusion_z`](#asimov_exclusion_z) | `rm_physstats_asimov_exclusion_z` | `rm_physstats_asimov_exclusion_z_f32` |
| [`cls_from_q`](#cls_from_q) | `rm_physstats_cls_from_q` | `rm_physstats_cls_from_q_f32` |
| [`expected_cls_limit`](#expected_cls_limit) | `rm_physstats_expected_cls_limit` | `rm_physstats_expected_cls_limit_f32` |
| [`p_value_from_q`](#p_value_from_q) | `rm_physstats_p_value_from_q` | `rm_physstats_p_value_from_q_f32` |
| [`p_value_q_tilde`](#p_value_q_tilde) | `rm_physstats_p_value_q_tilde` | `rm_physstats_p_value_q_tilde_f32` |
| [`cls_expected_limits`](#cls_expected_limits) | `rm_physstats_cls_expected_limits` | `rm_physstats_cls_expected_limits_f32` |
| [`cls_upper_limit`](#cls_upper_limit) | `rm_physstats_cls_upper_limit` | `rm_physstats_cls_upper_limit_f32` |
| [`cls_values`](#cls_values) | `rm_physstats_cls_values` | `rm_physstats_cls_values_f32` |
| [`discovery_count`](#discovery_count) | `rm_physstats_discovery_count` | `rm_physstats_discovery_count_f32` |
| [`discovery_p_value`](#discovery_p_value) | `rm_physstats_discovery_p_value` | `rm_physstats_discovery_p_value_f32` |
| [`lr_discovery_z`](#lr_discovery_z) | `rm_physstats_lr_discovery_z` | `rm_physstats_lr_discovery_z_f32` |
| [`fc_acceptance`](#fc_acceptance) | `rm_physstats_fc_acceptance` | `rm_physstats_fc_acceptance_f32` |
| [`fc_interval`](#fc_interval) | `rm_physstats_fc_interval` | `rm_physstats_fc_interval_f32` |
| [`gross_vitells_p_global`](#gross_vitells_p_global) | `rm_physstats_gross_vitells_p_global` | `rm_physstats_gross_vitells_p_global_f32` |
| [`sidak_p_global`](#sidak_p_global) | `rm_physstats_sidak_p_global` | `rm_physstats_sidak_p_global_f32` |
| [`trials_factor`](#trials_factor) | `rm_physstats_trials_factor` | `rm_physstats_trials_factor_f32` |
| [`central_interval`](#central_interval) | `rm_physstats_central_interval` | `rm_physstats_central_interval_f32` |
| [`lower_limit`](#lower_limit) | `rm_physstats_lower_limit` | `rm_physstats_lower_limit_f32` |
| [`upper_limit`](#upper_limit) | `rm_physstats_upper_limit` | `rm_physstats_upper_limit_f32` |
| [`normal_cdf`](#normal_cdf) | `rm_physstats_normal_cdf` | `rm_physstats_normal_cdf_f32` |
| [`normal_sf`](#normal_sf) | `rm_physstats_normal_sf` | `rm_physstats_normal_sf_f32` |
| [`z_from_p`](#z_from_p) | `rm_physstats_z_from_p` | `rm_physstats_z_from_p_f32` |
| [`li_ma_z`](#li_ma_z) | `rm_physstats_li_ma_z` | `rm_physstats_li_ma_z_f32` |
| [`onoff_profile_b`](#onoff_profile_b) | `rm_physstats_onoff_profile_b` | `rm_physstats_onoff_profile_b_f32` |
| [`onoff_q`](#onoff_q) | `rm_physstats_onoff_q` | `rm_physstats_onoff_q_f32` |
| [`poisson_cdf`](#poisson_cdf) | `rm_physstats_poisson_cdf` | `rm_physstats_poisson_cdf_f32` |
| [`poisson_pmf`](#poisson_pmf) | `rm_physstats_poisson_pmf` | `rm_physstats_poisson_pmf_f32` |
| [`poisson_sf`](#poisson_sf) | `rm_physstats_poisson_sf` | `rm_physstats_poisson_sf_f32` |

### `asimov_discovery_z`

- **In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:**

  ```c
  int32_t rm_physstats_asimov_discovery_z(double s, double b, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_asimov_discovery_z_f32(float s, float b, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` (`float` in `_f32`) | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number above 0. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The expected discovery significance, in standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or `s / b` is not finite.
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_asimov_discovery_z(20.0, 100.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_asimov_discovery_z_f32(20.0f, 100.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=1.93834301158209
  code=0 out=1.938343
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `asimov_discovery_z_unc`

- **In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:**

  ```c
  int32_t rm_physstats_asimov_discovery_z_unc(double s, double b, double sigma_b, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_asimov_discovery_z_unc_f32(float s, float b, float sigma_b, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` (`float` in `_f32`) | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number above 0. |
  | `sigma_b` | `double` (`float` in `_f32`) | events (expected count) | The uncertainty of the background count. | A finite number, 0 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The expected discovery significance, in standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_asimov_discovery_z_unc(20.0, 100.0, 10.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_asimov_discovery_z_unc_f32(20.0f, 100.0f, 10.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=1.34933113676598
  code=0 out=1.349331
  ```

- **Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `asimov_exclusion_z`

- **In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:**

  ```c
  int32_t rm_physstats_asimov_exclusion_z(double s, double b, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_asimov_exclusion_z_f32(float s, float b, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` (`float` in `_f32`) | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number above 0. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The expected exclusion significance, in standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or `s / b` is not finite.
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_asimov_exclusion_z(20.0, 100.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_asimov_exclusion_z_f32(20.0f, 100.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=1.88034269249227
  code=0 out=1.880343
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `cls_from_q`

- **In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:**

  ```c
  int32_t rm_physstats_cls_from_q(double q, double q_asimov, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_cls_from_q_f32(float q, float q_asimov, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double` (`float` in `_f32`) | none | The test statistic of the data. | A finite number, 0 or more. |
  | `q_asimov` | `double` (`float` in `_f32`) | none | The test statistic of the Asimov data. | A finite number, 0 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. CLs, a number from 0 to 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_cls_from_q(2.0, 9.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_cls_from_q_f32(2.0f, 9.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.0833500355650766
  code=0 out=0.08335005
  ```

- **Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `expected_cls_limit`

- **In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:**

  ```c
  int32_t rm_physstats_expected_cls_limit(double sigma, double cl, double n_sigma, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_expected_cls_limit_f32(float sigma, float cl, float n_sigma, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | `double` (`float` in `_f32`) | none | The spread of the signal estimate. | A finite number above 0. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `n_sigma` | `double` (`float` in `_f32`) | standard deviations | The band, in standard deviations from the median (0 is the median). | A finite number. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The expected limit, in the unit of `sigma`.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the p-value is outside the normal range (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_expected_cls_limit(1.0, 0.95, 0.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_expected_cls_limit_f32(1.0f, 0.95f, 0.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=1.95996398454005
  code=0 out=1.959964
  ```

- **Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### `p_value_from_q`

- **In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:**

  ```c
  int32_t rm_physstats_p_value_from_q(double q, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_p_value_from_q_f32(float q, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double` (`float` in `_f32`) | none | The test statistic. | A finite number, 0 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out` (a pointer to the whole array). A pair `[p, z]`: the p-value and the significance in standard deviations.
  - `out[0]` (`p`): the p-value, from 0 to 1.
  - `out[1]` (`z`): the significance, in standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out[2];
  int32_t code = rm_physstats_p_value_from_q(9.0, &out, NULL);
  printf("code=%d p=%.15g z=%.15g\n", code, out[0], out[1]);
  float outf[2];
  code = rm_physstats_p_value_from_q_f32(9.0f, &outf, NULL);
  printf("code=%d p=%.7g z=%.7g\n", code, outf[0], outf[1]);
  ```

  ```text
  code=0 p=0.00134989803163009 z=3
  code=0 p=0.001349899 z=3
  ```

- **Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `p_value_q_tilde`

- **In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:**

  ```c
  int32_t rm_physstats_p_value_q_tilde(double q, double mu_over_sigma, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_p_value_q_tilde_f32(float q, float mu_over_sigma, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double` (`float` in `_f32`) | none | The test statistic. | A finite number, 0 or more. |
  | `mu_over_sigma` | `double` (`float` in `_f32`) | none | The tested signal divided by its spread. | A finite number above 0. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out` (a pointer to the whole array). A pair `[p, z]`: the p-value and the significance in standard deviations.
  - `out[0]` (`p`): the p-value, from 0 to 1.
  - `out[1]` (`z`): the significance, in standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out[2];
  int32_t code = rm_physstats_p_value_q_tilde(9.0, 2.0, &out, NULL);
  printf("code=%d p=%.15g z=%.15g\n", code, out[0], out[1]);
  float outf[2];
  code = rm_physstats_p_value_q_tilde_f32(9.0f, 2.0f, &outf, NULL);
  printf("code=%d p=%.7g z=%.7g\n", code, outf[0], outf[1]);
  ```

  ```text
  code=0 p=0.000577025042390766 z=3.25
  code=0 p=0.0005770255 z=3.25
  ```

- **Method:** It uses the asymptotic formula with a boundary at zero signal.

### `cls_expected_limits`

- **In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:**

  ```c
  int32_t rm_physstats_cls_expected_limits(double b, double cl, double (*out)[5], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_cls_expected_limits_f32(float b, float cl, float (*out)[5], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double (*out)[5]` (`float` in `_f32`). Pass `&out` (a pointer to the whole array). Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.
  - `out[0]` (`minus_2`): expected limit at -2 standard deviations.
  - `out[1]` (`minus_1`): expected limit at -1 standard deviation.
  - `out[2]` (`median`): expected limit at the median.
  - `out[3]` (`plus_1`): expected limit at +1 standard deviation.
  - `out[4]` (`plus_2`): expected limit at +2 standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or a quantile count passes 1,000,000 or the root search fails (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out[5];
  int32_t code = rm_physstats_cls_expected_limits(4.0, 0.95, &out, NULL);
  printf("code=%d minus_2=%.15g minus_1=%.15g median=%.15g plus_1=%.15g plus_2=%.15g\n", code, out[0], out[1], out[2], out[3], out[4]);
  float outf[5];
  code = rm_physstats_cls_expected_limits_f32(4.0f, 0.95f, &outf, NULL);
  printf("code=%d minus_2=%.7g minus_1=%.7g median=%.7g plus_1=%.7g plus_2=%.7g\n", code, outf[0], outf[1], outf[2], outf[3], outf[4]);
  ```

  ```text
  code=0 minus_2=3.52986828060574 minus_1=4.1844429618884 median=5.88810512081474 plus_1=8.05393765910853 plus_2=10.4774992993163
  code=0 minus_2=3.529868 minus_1=4.184442 median=5.888105 plus_1=8.053938 plus_2=10.4775
  ```

- **Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### `cls_upper_limit`

- **In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:**

  ```c
  int32_t rm_physstats_cls_upper_limit(uint32_t n, double b, double cl, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_cls_upper_limit_f32(uint32_t n, float b, float cl, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The upper limit of the signal, as an expected count.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the search for the root fails (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_cls_upper_limit(5, 4.0, 0.95, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_cls_upper_limit_f32(5, 4.0f, 0.95f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=6.92411061075284
  code=0 out=6.92411
  ```

- **Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `cls_values`

- **In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:**

  ```c
  int32_t rm_physstats_cls_values(uint32_t n, double s, double b, double (*out)[3], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_cls_values_f32(uint32_t n, float s, float b, float (*out)[3], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `s` | `double` (`float` in `_f32`) | events (expected count) | The expected signal count. | A finite number, 0 or more. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
  - Also: The sum `s + b` must also be at most 10,000,000.
- **Result:** the output pointer is `double (*out)[3]` (`float` in `_f32`). Pass `&out` (a pointer to the whole array). Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.
  - `out[0]` (`cls_sb`): CLs+b, a probability from 0 to 1.
  - `out[1]` (`cls_b`): CLb, a probability from 0 to 1.
  - `out[2]` (`cls`): CLs, the first divided by the second.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or `CLb` is too small for the type (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out[3];
  int32_t code = rm_physstats_cls_values(5, 3.0, 4.0, &out, NULL);
  printf("code=%d cls_sb=%.15g cls_b=%.15g cls=%.15g\n", code, out[0], out[1], out[2]);
  float outf[3];
  code = rm_physstats_cls_values_f32(5, 3.0f, 4.0f, &outf, NULL);
  printf("code=%d cls_sb=%.7g cls_b=%.7g cls=%.7g\n", code, outf[0], outf[1], outf[2]);
  ```

  ```text
  code=0 cls_sb=0.300708276174361 cls_b=0.785130387030405 cls=0.383004251448894
  code=0 cls_sb=0.3007083 cls_b=0.7851304 cls=0.3830042
  ```

- **Method:** It takes Poisson lower-tail sums and divides them.

### `discovery_count`

- **In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:**

  ```c
  int32_t rm_physstats_discovery_count(double b, double z, uint32_t *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_discovery_count_f32(float b, float z, uint32_t *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
  | `z` | `double` (`float` in `_f32`) | standard deviations | The significance you want, in standard deviations. | A finite number above 0. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `uint32_t *out` (`uint32_t` in `_f32`). Pass `&out`. The smallest whole count that reaches the significance.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the count would pass 1,000,000 (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  uint32_t out;
  int32_t code = rm_physstats_discovery_count(4.0, 3.0, &out, NULL);
  printf("code=%d out=%u\n", code, (unsigned)out);
  uint32_t outf;
  code = rm_physstats_discovery_count_f32(4.0f, 3.0f, &outf, NULL);
  printf("code=%d out=%u\n", code, (unsigned)outf);
  ```

  ```text
  code=0 out=12
  code=0 out=12
  ```

- **Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### `discovery_p_value`

- **In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:**

  ```c
  int32_t rm_physstats_discovery_p_value(uint32_t n, double b, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_discovery_p_value_f32(uint32_t n, float b, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 1 to 1,000,000. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out` (a pointer to the whole array). A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.
  - `out[0]` (`p`): the p-value, from 0 to 1.
  - `out[1]` (`z`): the significance, in standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the p-value is too small for the type or is not below 1 (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out[2];
  int32_t code = rm_physstats_discovery_p_value(12, 4.0, &out, NULL);
  printf("code=%d p=%.15g z=%.15g\n", code, out[0], out[1]);
  float outf[2];
  code = rm_physstats_discovery_p_value_f32(12, 4.0f, &outf, NULL);
  printf("code=%d p=%.7g z=%.7g\n", code, outf[0], outf[1]);
  ```

  ```text
  code=0 p=0.00091522914727006 z=3.11644498788428
  code=0 p=0.000915228 z=3.116445
  ```

- **Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `lr_discovery_z`

- **In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:**

  ```c
  int32_t rm_physstats_lr_discovery_z(uint32_t n, double b, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_lr_discovery_z_f32(uint32_t n, float b, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number above 0, up to 10,000,000. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The significance in standard deviations. It is negative when `n` is below `b`.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_lr_discovery_z(12, 4.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_lr_discovery_z_f32(12, 4.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=3.21973522638658
  code=0 out=3.219735
  ```

- **Method:** It uses the signed square root of the likelihood ratio test statistic.

### `fc_acceptance`

- **In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:**

  ```c
  int32_t rm_physstats_fc_acceptance(double mu, double b, double cl, uint32_t (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_fc_acceptance_f32(float mu, float b, float cl, uint32_t (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | `double` (`float` in `_f32`) | events (expected count) | The signal mean you test. | A finite number from 0 to 10,000,000. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `uint32_t (*out)[2]` (`uint32_t` in `_f32`). Pass `&out` (a pointer to the whole array). A pair `[low, high]` of whole counts. Counts between them are accepted.
  - `out[0]` (`n_min`): lowest accepted count.
  - `out[1]` (`n_max`): highest accepted count.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`). The sum `mu + b` must also be at most 10,000,000.
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  uint32_t out[2];
  int32_t code = rm_physstats_fc_acceptance(2.0, 3.0, 0.9, &out, NULL);
  printf("code=%d n_min=%u n_max=%u\n", code, (unsigned)out[0], (unsigned)out[1]);
  uint32_t outf[2];
  code = rm_physstats_fc_acceptance_f32(2.0f, 3.0f, 0.9f, &outf, NULL);
  printf("code=%d n_min=%u n_max=%u\n", code, (unsigned)outf[0], (unsigned)outf[1]);
  ```

  ```text
  code=0 n_min=2 n_max=9
  code=0 n_min=2 n_max=9
  ```

- **Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `fc_interval`

- **In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:**

  ```c
  int32_t rm_physstats_fc_interval(uint32_t n, double b, double cl, double step, double mu_max, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_fc_interval_f32(uint32_t n, float b, float cl, float step, float mu_max, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `b` | `double` (`float` in `_f32`) | events (expected count) | The expected background count. | A finite number from 0 to 10,000,000. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `step` | `double` (`float` in `_f32`) | events (signal mean) | The spacing of the signal values to try. | A finite number above 0. |
  | `mu_max` | `double` (`float` in `_f32`) | events (signal mean) | The largest signal value to try. | A finite number, 0 or more. `mu_max / step` must be at most 1,000,000. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out` (a pointer to the whole array). A pair `[low, high]` of signal values on the grid.
  - `out[0]` (`mu_min`): low end of the range, in expected events.
  - `out[1]` (`mu_max`): high end of the range, in expected events.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out[2];
  int32_t code = rm_physstats_fc_interval(5, 3.0, 0.9, 0.05, 20.0, &out, NULL);
  printf("code=%d mu_min=%.15g mu_max=%.15g\n", code, out[0], out[1]);
  float outf[2];
  code = rm_physstats_fc_interval_f32(5, 3.0f, 0.9f, 0.05f, 20.0f, &outf, NULL);
  printf("code=%d mu_min=%.7g mu_max=%.7g\n", code, outf[0], outf[1]);
  ```

  ```text
  code=0 mu_min=0 mu_max=6.95
  code=0 mu_min=0 mu_max=6.95
  ```

- **Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

### `gross_vitells_p_global`

- **In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:**

  ```c
  int32_t rm_physstats_gross_vitells_p_global(double q, double n_ref, double q_ref, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_gross_vitells_p_global_f32(float q, float n_ref, float q_ref, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double` (`float` in `_f32`) | none | The test statistic of the peak. | A finite number, 0 or more. |
  | `n_ref` | `double` (`float` in `_f32`) | none | The expected number of up-crossings at the level `q_ref`. | A finite number, 0 or more. |
  | `q_ref` | `double` (`float` in `_f32`) | none | The reference level. | A finite number, 0 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The global p-value bound. It is not cut at 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the result is not finite (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_gross_vitells_p_global(16.0, 3.0, 1.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_gross_vitells_p_global_f32(16.0f, 3.0f, 1.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.00169092435227662
  code=0 out=0.001690924
  ```

- **Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `sidak_p_global`

- **In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:**

  ```c
  int32_t rm_physstats_sidak_p_global(double p_local, double trials, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_sidak_p_global_f32(float p_local, float trials, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p_local` | `double` (`float` in `_f32`) | none (probability) | The local p-value. | A finite number from 0 to 1. |
  | `trials` | `double` (`float` in `_f32`) | none | The number of independent trials. | A finite number, 1 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The global p-value, from 0 to 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_sidak_p_global(0.01, 5.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_sidak_p_global_f32(0.01f, 5.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.0490099501
  code=0 out=0.04900995
  ```

- **Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### `trials_factor`

- **In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:**

  ```c
  int32_t rm_physstats_trials_factor(double q, double n_ref, double q_ref, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_trials_factor_f32(float q, float n_ref, float q_ref, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double` (`float` in `_f32`) | none | The test statistic of the peak. | A finite number, 0 or more. |
  | `n_ref` | `double` (`float` in `_f32`) | none | The expected number of up-crossings at the level `q_ref`. | A finite number, 0 or more. |
  | `q_ref` | `double` (`float` in `_f32`) | none | The reference level. | A finite number, 0 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The ratio of the global p-value to the local p-value.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the local p-value is too small for the type (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_trials_factor(16.0, 3.0, 1.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_trials_factor_f32(16.0f, 3.0f, 1.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=53.389897408707
  code=0 out=53.38988
  ```

- **Method:** It divides `gross_vitells_p_global` by the local p-value.

### `central_interval`

- **In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:**

  ```c
  int32_t rm_physstats_central_interval(uint32_t n, double cl, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_central_interval_f32(uint32_t n, float cl, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out` (a pointer to the whole array). A pair `[low, high]` of expected counts.
  - `out[0]` (`mu_min`): low end of the range, in expected events.
  - `out[1]` (`mu_max`): high end of the range, in expected events.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out[2];
  int32_t code = rm_physstats_central_interval(3, 0.9, &out, NULL);
  printf("code=%d mu_min=%.15g mu_max=%.15g\n", code, out[0], out[1]);
  float outf[2];
  code = rm_physstats_central_interval_f32(3, 0.9f, &outf, NULL);
  printf("code=%d mu_min=%.7g mu_max=%.7g\n", code, outf[0], outf[1]);
  ```

  ```text
  code=0 mu_min=0.817691447163954 mu_max=7.75365652793273
  code=0 mu_min=0.8176915 mu_max=7.753656
  ```

- **Method:** It puts half of the missing probability in each tail.

### `lower_limit`

- **In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:**

  ```c
  int32_t rm_physstats_lower_limit(uint32_t n, double cl, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_lower_limit_f32(uint32_t n, float cl, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The lower limit of the mean, as an expected count. It is 0 when `n` is 0.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_lower_limit(3, 0.9, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_lower_limit_f32(3, 0.9f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=1.10206532824932
  code=0 out=1.102066
  ```

- **Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `upper_limit`

- **In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:**

  ```c
  int32_t rm_physstats_upper_limit(uint32_t n, double cl, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_upper_limit_f32(uint32_t n, float cl, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `cl` | `double` (`float` in `_f32`) | fraction | The confidence level, as a fraction (0.9 means 90 percent). | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The upper limit of the mean, as an expected count.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_upper_limit(3, 0.9, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_upper_limit_f32(3, 0.9f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=6.68078306825586
  code=0 out=6.680783
  ```

- **Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `normal_cdf`

- **In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:**

  ```c
  int32_t rm_physstats_normal_cdf(double z, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_normal_cdf_f32(float z, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `double` (`float` in `_f32`) | standard deviations | The distance from the middle, in standard deviations. | Any number that is not NaN. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The lower-tail probability, from 0 to 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `z` is NaN (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_normal_cdf(1.3, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_normal_cdf_f32(1.3f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.90319951541439
  code=0 out=0.9031995
  ```

- **Method:** It uses the error function.

### `normal_sf`

- **In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- **Call:**

  ```c
  int32_t rm_physstats_normal_sf(double z, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_normal_sf_f32(float z, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `double` (`float` in `_f32`) | standard deviations | The distance from the middle, in standard deviations. | Any number that is not NaN (not a number). |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The upper-tail probability, from 0 to 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `z` is NaN (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_normal_sf(3.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_normal_sf_f32(3.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.00134989803163009
  code=0 out=0.001349899
  ```

- **Method:** It uses the complementary error function, so small tails stay exact.

### `z_from_p`

- **In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:**

  ```c
  int32_t rm_physstats_z_from_p(double p, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_z_from_p_f32(float p, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` (`float` in `_f32`) | none (probability) | The p-value (a probability). | At least the smallest normal number of the type, and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The significance `z`, in standard deviations.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_z_from_p(0.00135, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_z_from_p_f32(0.00135f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=2.99997699270339
  code=0 out=2.999977
  ```

- **Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### `li_ma_z`

- **In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:**

  ```c
  int32_t rm_physstats_li_ma_z(uint32_t n_on, uint32_t n_off, double alpha, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_li_ma_z_f32(uint32_t n_on, uint32_t n_off, float alpha, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `uint32_t` | events | The count in the signal region. | A whole number, 0 to 1,000,000. |
  | `n_off` | `uint32_t` | events | The count in the control region. | A whole number, 0 to 1,000,000. |
  | `alpha` | `double` (`float` in `_f32`) | none | The ratio of the exposure of the signal region to that of the control region. | A finite number above 0. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The significance in standard deviations. It is 0 when both counts are 0.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_li_ma_z(30, 50, 0.5, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_li_ma_z_f32(30, 50, 0.5f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.783026197279433
  code=0 out=0.7830262
  ```

- **Method:** It uses the signed square root of the likelihood ratio.

### `onoff_profile_b`

- **In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:**

  ```c
  int32_t rm_physstats_onoff_profile_b(uint32_t n_on, uint32_t n_off, double tau, double s, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_onoff_profile_b_f32(uint32_t n_on, uint32_t n_off, float tau, float s, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `uint32_t` | events | The count in the signal region. | A whole number, 0 to 1,000,000. |
  | `n_off` | `uint32_t` | events | The count in the control region. | A whole number, 0 to 1,000,000. |
  | `tau` | `double` (`float` in `_f32`) | none | The ratio of the control exposure to the signal exposure. | A finite number above 0. |
  | `s` | `double` (`float` in `_f32`) | events (expected count) | The fixed signal count. | A finite number, 0 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The fitted background in the signal region, as an expected count.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the result is not finite (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_onoff_profile_b(30, 50, 2.0, 5.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_onoff_profile_b_f32(30, 50, 2.0f, 5.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=25
  code=0 out=25
  ```

- **Method:** It solves a quadratic equation in closed form.

### `count_ratio_interval`

- **In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

- **Call:**

  ```c
  int32_t rm_physstats_count_ratio_interval(uint32_t a, uint32_t b, double exposure_a, double exposure_b, double cl, uint32_t method, double prior_a, double prior_b, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_count_ratio_interval_f32(uint32_t a, uint32_t b, float exposure_a, float exposure_b, float cl, uint32_t method, float prior_a, float prior_b, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:** `a` and `b` are counts (both not 0); `exposure_a` and `exposure_b` are exposures above 0; `cl` is the central level in (0, 1); `method` is 0 (exact), 1 (wilson) or 2 (bayes, with `prior_a` and `prior_b` above 0; the priors are ignored for 0 and 1); `out` must not be null; `detail` may be null.
- **Result:** `out` is `[low, high]`. `low` is 0 when `a` is 0.
- **Absent limit:** when the upper limit does not exist (`b` is 0 with exact or wilson), the function sets `out[1]` to NaN, writes `out[0]`, and returns `RM_PHYSSTATS_ABSENT_LIMIT`. It never gives 0 for an absent limit. When both limits exist it returns `RM_PHYSSTATS_OK`.
- **Errors:** a negative count cannot be passed (`uint32_t`); a count above 1,000,000, both counts 0, an exposure not above 0, `cl` outside (0, 1) or a `method` above 2 give `RM_PHYSSTATS_INVALID_INPUT`; a null `out` gives `RM_PHYSSTATS_NULL_POINTER`. Then no number is written.

### `hardness_ratio_interval`

- **In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

- **Call:**

  ```c
  int32_t rm_physstats_hardness_ratio_interval(uint32_t hard, uint32_t soft, double exposure_hard, double exposure_soft, double cl, uint32_t method, double prior_a, double prior_b, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_hardness_ratio_interval_f32(uint32_t hard, uint32_t soft, float exposure_hard, float exposure_soft, float cl, uint32_t method, float prior_a, float prior_b, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:** `hard` and `soft` are counts (both not 0); `exposure_hard` and `exposure_soft` are exposures above 0; `cl` is the central level in (0, 1); `method` is 0 (exact), 1 (wilson) or 2 (bayes, with `prior_a` and `prior_b` above 0; the priors are ignored for 0 and 1); `out` must not be null; `detail` may be null.
- **Result:** `out` is `[low, high]`. Both are inside [-1, 1].
- **Absent limit:** no limit is absent. When the upper limit of the rate ratio does not exist, the upper hardness limit is 1. The function returns `RM_PHYSSTATS_OK`.
- **Errors:** a negative count cannot be passed (`uint32_t`); a count above 1,000,000, both counts 0, an exposure not above 0, `cl` outside (0, 1) or a `method` above 2 give `RM_PHYSSTATS_INVALID_INPUT`; a null `out` gives `RM_PHYSSTATS_NULL_POINTER`. Then no number is written.

### `onoff_q`

- **In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:**

  ```c
  int32_t rm_physstats_onoff_q(uint32_t n_on, uint32_t n_off, double tau, double s, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_onoff_q_f32(uint32_t n_on, uint32_t n_off, float tau, float s, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `uint32_t` | events | The count in the signal region. | A whole number, 0 to 1,000,000. |
  | `n_off` | `uint32_t` | events | The count in the control region. | A whole number, 0 to 1,000,000. |
  | `tau` | `double` (`float` in `_f32`) | none | The ratio of the control exposure to the signal exposure. | A finite number above 0. |
  | `s` | `double` (`float` in `_f32`) | events (expected count) | The signal count to test. | A finite number, 0 or more. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The test statistic `q`, 0 or more.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its allowed range or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the result is not finite (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NO_VALUE`: the inputs are valid, but the result is not a usable number (too small, too large or not found). Change the inputs.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_onoff_q(30, 50, 2.0, 5.0, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_onoff_q_f32(30, 50, 2.0f, 5.0f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0
  code=0 out=0
  ```

- **Method:** It compares the likelihood at the fitted background with the best fit.

### `onoff_p_bi`

- **In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:**

  ```c
  int32_t rm_physstats_onoff_p_bi(uint32_t n_on, uint32_t n_off, double tau, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_onoff_p_bi_f32(uint32_t n_on, uint32_t n_off, float tau, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `uint32_t` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `n_off` | `uint32_t` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `double` (`float` in `_f32`) | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. |
- **Result:** the output pointer is `double *out` (`float *` in `_f32`). The p-value in 0 to 1. For `n_on = 0` it is 1.
  - The caller owns the output. The library allocates nothing. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`RM_PHYSSTATS_INVALID_INPUT`), or the incomplete beta function has no value (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

### `onoff_z_bi`

- **In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:**

  ```c
  int32_t rm_physstats_onoff_z_bi(uint32_t n_on, uint32_t n_off, double tau, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_onoff_z_bi_f32(uint32_t n_on, uint32_t n_off, float tau, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `uint32_t` | none | the count in the signal region | A whole number, 1 to 1,000,000. |
  | `n_off` | `uint32_t` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `double` (`float` in `_f32`) | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. |
- **Result:** the output pointer is `double *out` (`float *` in `_f32`). The significance in standard deviations. It is negative when the p-value is above 1/2.
  - The caller owns the output. The library allocates nothing. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`RM_PHYSSTATS_INVALID_INPUT`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

### `fc_gauss_acceptance`

- **In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:**

  ```c
  int32_t rm_physstats_fc_gauss_acceptance(double m, double cl, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_fc_gauss_acceptance_f32(float m, float cl, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `double` (`float` in `_f32`) | none | the true mean | A finite number, 0 or more. |
  | `cl` | `double` (`float` in `_f32`) | none | the confidence level | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out`. A pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.
  - The caller owns the output. The library allocates nothing. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `m` or `cl` is outside its limits or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or `cl` is too near 1 for the type (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### `fc_gauss_interval`

- **In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:**

  ```c
  int32_t rm_physstats_fc_gauss_interval(double x, double cl, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_fc_gauss_interval_f32(float x, float cl, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | the measured value | A finite number of any sign. |
  | `cl` | `double` (`float` in `_f32`) | none | the confidence level | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out`. A pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.
  - The caller owns the output. The library allocates nothing. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `x` or `cl` is outside its limits or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### `fc_gauss_interval_sigma`

- **In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:**

  ```c
  int32_t rm_physstats_fc_gauss_interval_sigma(double x, double sigma, double cl, double (*out)[2], RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_fc_gauss_interval_sigma_f32(float x, float sigma, float cl, float (*out)[2], RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | the measured value | A finite number of any sign. |
  | `sigma` | `double` (`float` in `_f32`) | none | the standard deviation of the measurement | A finite number above 0. |
  | `cl` | `double` (`float` in `_f32`) | none | the confidence level | A finite number above 0 and below 1. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. |
- **Result:** the output pointer is `double (*out)[2]` (`float` in `_f32`). Pass `&out`. A pair `[lo, hi]` of the same type, in the unit of `x`.
  - The caller owns the output. The library allocates nothing. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. an input is outside its limits or is not a finite number (`RM_PHYSSTATS_INVALID_INPUT`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`RM_PHYSSTATS_NO_VALUE`).
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

### `poisson_cdf`

- **In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:**

  ```c
  int32_t rm_physstats_poisson_cdf(uint32_t n, double mu, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_poisson_cdf_f32(uint32_t n, float mu, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `mu` | `double` (`float` in `_f32`) | events (expected count) | The expected number of events. | A finite number from 0 to 10,000,000. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The probability of `n` events or fewer, from 0 to 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_poisson_cdf(10, 3.2, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_poisson_cdf_f32(10, 3.2f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.999502832195251
  code=0 out=0.9995028
  ```

- **Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `poisson_pmf`

- **In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:**

  ```c
  int32_t rm_physstats_poisson_pmf(uint32_t n, double mu, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_poisson_pmf_f32(uint32_t n, float mu, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `mu` | `double` (`float` in `_f32`) | events (expected count) | The expected number of events. | A finite number from 0 to 10,000,000. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The probability of exactly `n` events, from 0 to 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_poisson_pmf(10, 3.2, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_poisson_pmf_f32(10, 3.2f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.00126472006343537
  code=0 out=0.001264719
  ```

- **Method:** It works in logarithms, so large counts do not overflow.

### `poisson_sf`

- **In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:**

  ```c
  int32_t rm_physstats_poisson_sf(uint32_t n, double mu, double *out, RmPhysstatsErrorDetail *detail);
  int32_t rm_physstats_poisson_sf_f32(uint32_t n, float mu, float *out, RmPhysstatsErrorDetail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | events | The number of events you counted. | A whole number, 0 to 1,000,000. |
  | `mu` | `double` (`float` in `_f32`) | events (expected count) | The expected number of events. | A finite number from 0 to 10,000,000. |
  | `out` | see Result | see Result | Output pointer. It must not be null. | Aligned, writable storage that does not overlap `detail`. |
  | `detail` | `RmPhysstatsErrorDetail *` | none | Optional error detail. The caller owns it. | May be null. You need not set it before the call. |
- **Result:** the output pointer is `double *out` (`float` in `_f32`). Pass `&out`. The probability of `n` events or more, from 0 to 1.
  - The caller owns the output. The library allocates nothing. After an error the output has its old value. Read it only when the return code is `RM_PHYSSTATS_OK`.
- **Errors:** the function returns a code that is not 0. `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (`RM_PHYSSTATS_INVALID_INPUT`).
  - `RM_PHYSSTATS_INVALID_INPUT`: an input is outside its limits. Change the input to a value inside the limits of the Inputs table.
  - `RM_PHYSSTATS_NULL_POINTER`: `out` is null. Pass storage for the result.
  - Read the detail with `detail->field` and `detail->reason`. See Errors.
- **Example:** the code calls the `double` function and then its `float` twin. The `float` result prints with 7 digits.

  ```c
  double out;
  int32_t code = rm_physstats_poisson_sf(10, 3.2, &out, NULL);
  printf("code=%d out=%.15g\n", code, out);
  float outf;
  code = rm_physstats_poisson_sf_f32(10, 3.2f, &outf, NULL);
  printf("code=%d out=%.7g\n", code, outf);
  ```

  ```text
  code=0 out=0.00176188786818463
  code=0 out=0.001761886
  ```

- **Method:** It uses the upper tail directly, so a small tail keeps its digits.

## Errors

Zero (`RM_PHYSSTATS_OK`) means success. Any other value is an error code:

```text
code = kind + 256 * parameter_position
kind = rm_physstats_error_kind(code)
```

`parameter_position` counts from 1 in the C argument list. It is 0 when no argument matches the error. For an argument, `code / 256 - 1` is its position counted from 0. `rm_physstats_error_kind_name(code)` returns the name of the kind as a static string. Do not change it or free it.

### Return codes and error details

| Kind constant | Value | Name | When it is returned | What to correct |
|---|---:|---|---|---|
| `RM_PHYSSTATS_OK` | 0 | `ok` | Success. | Nothing. |
| `RM_PHYSSTATS_INVALID_INPUT` | 1 | `invalid_input` | An input is outside its limits, or is NaN or infinite. | Change the input. |
| `RM_PHYSSTATS_NO_VALUE` | 2 | `no_value` | The inputs are valid, but the result is not a usable number. | Change the inputs. |
| `RM_PHYSSTATS_NULL_POINTER` | 3 | `null_pointer` | The output pointer is null. | Pass real storage. |
| `RM_PHYSSTATS_PANIC` | 4 | `panic` | An internal panic was caught (default build). | Report it as a fault. |
| `RM_PHYSSTATS_UNKNOWN_ERROR` | 5 | `unknown_error` | An error that this version does not know. | Report it as a fault. |
| `RM_PHYSSTATS_ABSENT_LIMIT` | 6 | `absent_limit` | A limit does not exist (for example the upper limit of a ratio when `b` is 0). The output for that limit is NaN, never a number such as 0. | Treat the limit as absent. The other limit is valid. |

An unknown kind has the name `unknown`. The library checks a null output pointer before the numerical inputs. Only `detail` may be null. A non-null pointer that is not valid cannot be found by these codes. Non-null pointers must point to aligned, writable storage of the declared type, and `out` and `detail` must not overlap.

The caller owns `RmPhysstatsErrorDetail`. You do not need to set it before a call. After an error, the output has its old value and the whole struct is written once. After success, the output is written first and then every field of the struct is set to zero.

| Field | Type | Meaning |
|---|---|---|
| `code` | `int32_t` | The full return code. |
| `set` | `uint32_t` | Mask of the number fields that hold a value. |
| `expected`, `found`, `index` | `uint64_t` | Integers, when the error carries them. |
| `expected_value`, `found_value` | `double` | Floating numbers, when the error carries them. |
| `field` | `char[32]` | Name of the input, or the name of the null output argument. It can be empty. |
| `reason` | `char[128]` | Text that explains the error. |

The mask constants `RM_PHYSSTATS_DETAIL_EXPECTED`, `..._FOUND`, `..._INDEX`, `..._EXPECTED_VALUE` and `..._FOUND_VALUE` are 1, 2, 4, 8 and 16. Read a number only when its bit is set. The present errors carry text only, so these numbers and the mask are 0. The text is UTF-8 with a zero at the end. It is cut at a character boundary when it is too long.

## Number types

Use the plain name for `double`, `_f32` for `float`, `_ratio` for `rm_ratio`
inputs, and `_i64` for `int64_t` inputs. An `int32_t` fits in `_i64` without loss.
C silently converts integers to `double`, including integers above 2^53. The
`_i64` form checks this conversion and returns an error instead of rounding an
integer. The ratio form normalizes signed denominators, rejects zero denominators,
and also rejects an integral ratio that cannot be represented exactly in `double`.
Other ratios round once to `double` before the existing numerical calculation.

All current ratio forms in the shared index (`docs/number-forms.tsv`) have rounded
results, so `_ratio` and `_i64` keep the plain output type. The `rm_ratio` input
struct has two `int64_t` fields, `num` and `den`. It is passed by value. Counts,
method selectors, output arrays, return codes and optional error details retain
their existing meaning. A float outside the finite `f32` range becomes an infinity
in C; the existing domain checks apply. For example, `z_from_p_f32` rejects
such a p-value. Normal tails retain their defined limits at infinity. Failed calls
preserve output storage.

```c
#include <stdio.h>
#include "ricemath_physstats.h"
int main(void) {
    float single = 0;
    double ratio = 0, integer = 0;
    rm_ratio zero = {0, 1};
    int32_t a = rm_physstats_normal_sf_f32(0.0f, &single, NULL);
    int32_t b = rm_physstats_normal_sf_ratio(zero, &ratio, NULL);
    int32_t c = rm_physstats_normal_sf_i64(INT64_C(0), &integer, NULL);
    printf("%d %.1f\n%d %.1f\n%d %.1f\n", a, (double)single, b, ratio, c, integer);
    return 0;
}
```

```text
0 0.5
0 0.5
0 0.5
```

`cash`, `cstat`, `cstat_expected` and `wstat` keep their existing `_f32` forms.
They have no `_ratio` or `_i64` form: converting their input lists needs
caller-supplied workspace that the present C binding does not provide. The library
allocates no storage. `onoff_profile_b_batch` has no plain C binding, so it has no
C number forms. The generated coverage table (`docs/c-number-forms.tsv`) checks these
exceptions against the shared index. Error-kind and version utilities have no real
parameters and need no number forms.

- Floating inputs and outputs are `double`. The `_f32` twins use `float`.
- Counts are `uint32_t` in both. A count must be at most 1,000,000. A larger count gives `RM_PHYSSTATS_INVALID_INPUT`.
- Poisson means are at most 10,000,000.
- `discovery_count` and `fc_acceptance` give `uint32_t` results.
- A result of 2, 3 or 5 values is an array. Pass a pointer to the whole array (`&result`).
- Array order: `[p, z]` for `p_value_from_q`, `p_value_q_tilde` and `discovery_p_value`; `[CLs+b, CLb, CLs]` for `cls_values`; five limits at -2, -1, 0, +1 and +2 standard deviations for `cls_expected_limits`; `[n_low, n_high]` for `fc_acceptance`; low and high ends for `fc_interval` and `central_interval`.
- `poisson_sf(n, mu)` includes `n`: it gives the probability of `n` events or more.

### Memory and threads

The library keeps no error state and gives you no memory to free. Calls from several threads need their own `out` and `detail` storage, or a lock around shared storage. The functions `rm_physstats_error_kind_name` and `rm_physstats_version` return static zero-terminated strings. Do not change them or free them. The default build catches a panic at the call boundary.

### Helper functions

| C function | Arguments | Result |
|---|---|---|
| `rm_physstats_error_kind` | `int32_t code` | `int32_t`: the kind, the low byte of the code. |
| `rm_physstats_error_kind_name` | `int32_t code` | `const char *`: static name of the kind. |
| `rm_physstats_version` | `void` | `const char *`: static version text of the C library. |

## Accuracy

The library was compared with trusted reference values. The check has 532 rows for `f64` and 517 rows for `f32`. Each row checks one result value or one expected error.

- The main reference is a calculation in 60 digits with the `mpmath` program. Where the `scipy` and `numpy` programs have the same function, their `f64` results were compared too.
- Each row has a bound: the error must stay below a small multiple of the rounding step of the type, scaled to the size of the result.
- The largest error found is 3095000000.0 rounding steps for `f64` (function `onoff_q`) and 8389000.0 rounding steps for `f32` (function `onoff_q`). Every row is inside its bound.
- This is a check against references. It is not a promise for every possible input.

## Prebuilt archives

Prebuilt archives are on the releases page at https://github.com/ricemath/ricemath-phys-stats/releases. A tag that starts with `v` or `c-v` makes a release.

Each archive has this name: `ricemath-phys-stats-capi-<version>-<target>.tar.gz`. On Windows the name ends in `.zip`.

| Archive name | Processor | Use |
| --- | --- | --- |
| `ricemath-phys-stats-capi-<version>-<target>` | Any processor of the target | Normal. Recommended. |
| `ricemath-phys-stats-capi-<version>-<target>-<level>` | x86-64-v3 or x86-64-v4 | Only for x86_64 Linux and x86_64 Windows. For a fixed processor level. |

The level archives are built without fused multiply-add, and the release checks that they give the same bits as the normal archive. A level that the build machine did not have is built and not run; the release text says so.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The end of the output lists `x86-64-v3 (supported, searched)` and so on. A program stops on a processor below the level of its archive. If you are not sure, use the normal archive.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each archive has the header in `include/`, the shared and static libraries in `lib/`, and the license files.

Each release has a file named `SHA256SUMS.txt`. Put it in the same folder as the archives. Then run this command:

```sh
sha256sum -c SHA256SUMS.txt
```

The batch functions `onoff_profile_b_batch` and `batch_kernel` are in the Rust library only.
Not in this language: onoff_profile_b_batch, batch_kernel, beta_cdf, beta_quantile, cash, cstat, cstat_expected, wstat, fraction_interval_bayes, fraction_interval_exact, fraction_interval_wilson, fraction_median_bayes

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

Newest first. This list holds only what a C user can see. The [full change log](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md) has all releases.

- **Unreleased:** if the registry does not have this version, build the C library from a checkout. It has 60 numerical functions and three helper functions.

## Help

Found a fault, or have a question? Open an issue at [the issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

## Rust uncertainty forms outside this C header

| Function | Reason |
|---|---|
| `beta_cdf_u` | not exported, the C form comes with its own task. |
| `beta_quantile_u` | not exported, the C form comes with its own task. |
| `fc_gauss_acceptance_u` | not exported, the C form comes with its own task. |
| `fc_gauss_interval_u` | not exported, the C form comes with its own task. |
| `fc_gauss_interval_sigma_u` | not exported, the C form comes with its own task. |
| `fraction_interval_bayes_u` | not exported, the C form comes with its own task. |
| `fraction_median_bayes_u` | not exported, the C form comes with its own task. |
| `fraction_interval_exact_u` | not exported, the C form comes with its own task. |
| `fraction_interval_wilson_u` | not exported, the C form comes with its own task. |
| `onoff_p_bi_u` | not exported, the C form comes with its own task. |
| `onoff_z_bi_u` | not exported, the C form comes with its own task. |
| `count_ratio_interval_u` | not exported, the C form comes with its own task. |
| `hardness_ratio_interval_u` | not exported, the C form comes with its own task. |
| `wstat_u` | not exported, the C form comes with its own task. |


## Technical notes

These notes are for people who maintain the binding.

- The C library calls the Rust code and has no formulas of its own: 30 numerical Rust functions are exposed as 60 C functions, plus 3 helper functions. A good output has the bits of the Rust result for the same precision.
- The header is made by a program that reads the binding declarations. Do not edit it by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

- The default build catches an unwinding panic at the numerical boundary. A build without `std` has no such catch.
- The gate builds the static and shared library, compares the exported names with the header, compiles the header as C99 and as C++11, runs `capi/tests/smoke.c`, and compares the output of `capi/examples/example.c` with the block below. It skips the comparison when `cc` is missing. `capi/tests/c_pages.rs` compiles the examples of this page and compares each output with the page.
- Domains and accuracy bounds of each function are the bounds of the [Rust function specs](https://github.com/ricemath/ricemath-phys-stats/blob/main/spec/).

### Checked example

[The C99 source](https://github.com/ricemath/ricemath-phys-stats/blob/main/capi/examples/example.c) uses five numerical modules, checks the return codes, passes scalar and array output storage, and shows the optional detail. The last call gives zero background on purpose, and prints the full code, kind, kind name, zero-based parameter position, field and reason.

<!-- expected output of capi/examples/example.c -->
```text
normal_sf(3) = 0.00134989803163009
asimov_discovery_z(10, 100) = 0.983991644756941
poisson_pmf(10, 3.2) = 0.00126472006343537
discovery_p_value(10, 3.2) = [0.00176188786818463, 2.91791749450578]
sidak_p_global_f32(0.01, 5) = 0.0490099
error: code=513 kind=1 name=invalid_input position=1 field=b reason=must be above 0
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

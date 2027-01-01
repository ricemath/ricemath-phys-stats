# Math::RiceMath::PhysStats, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-phys-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-phys-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-phys-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-phys-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-phys-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-phys-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-phys-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-phys-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-phys-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-phys-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-phys-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-phys-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-phys-stats/blob/main/vb/README.md)

This library does statistics for experiments that count rare events. You count events, for example the flashes in a detector, and you want to know if the count is only chance. The library gives you the probability of such a count and the strength of the evidence. It also gives you limits: the largest signal that your data still allows. Scientists in physics and astronomy use it, and so can anyone who counts rare events. For example: a detector counts 12 events when the background should give only 4. The library tells you how rare this is, as a p-value and as a significance in standard deviations. The Perl module `Math::RiceMath::PhysStats` gives you this in Perl.

The module has 30 functions. Each function has a double-precision form and a single-precision form with the ending `_f32`. The module calls a C library that is built from the same repository.

## Install

Install the C library before you install the Perl module. Download a C archive from
https://github.com/ricemath/ricemath-phys-stats/releases. Set `RICEMATH_PHYSSTATS_LIB` or
`RICEMATH_PHYS_STATS_LIB` to the full path of the library, or install it in a system library path.

Install the Perl module from CPAN with `cpanm Math::RiceMath::PhysStats`. See the
[Math::RiceMath::PhysStats page on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::PhysStats).
The module loads the C library on its first numerical call.

You can also build and install the module from a checkout of the repository.

Supported versions and platforms:

- Perl 5.20 or later, built with double-precision numbers.
- The Perl module `FFI::Platypus` 2.00 or later. The tests also need `Test2::V0`.
- Linux (the library has the ending `.so`) and macOS (the ending `.dylib`). You need a Rust toolchain to build the C library.

Build the C library and run the example program from the root of the checkout:

```sh
git clone https://github.com/ricemath/ricemath-phys-stats.git
cd ricemath-phys-stats
cargo build --release -p ricemath-phys-stats-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader looks for `libricemath_phys_stats_capi.so` in `target/release/` of the checkout. To use another library, set the variable `RICEMATH_PHYS_STATS_LIB` to its full path before the first call:

```sh
RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" \
  perl -Iperl/lib perl/examples/example.pl
```

The option `-Iperl/lib` lets Perl find the module. It does not select the library. Loading the module does not load the library. The library loads at the first numerical call.

To install the module in your Perl, run `perl Makefile.PL`, `make`, `make test` and `make install` in the folder `perl/`. An installed module still needs the path of the C library in `RICEMATH_PHYS_STATS_LIB`.

Use this import line. Nothing is exported by default, so name each function that you want:

```text
use Math::RiceMath::PhysStats qw(normal_sf poisson_pmf);
```

You can also call a function by its full name, for example `Math::RiceMath::PhysStats::normal_sf(3)`. The variable `$Math::RiceMath::PhysStats::VERSION` holds the version.

## Quick start

The first program makes five calls that give a result. It also makes a call with a background of 0, which is an error, and prints the error. Its source is the file `perl/examples/example.pl`.

```perl
#!/usr/bin/env perl
# Copyright 2026 Kevin J. Rice
package main;
use 5.020;
use strict;
use warnings;
use Carp                      qw(croak);
use Math::RiceMath::PhysStats qw(
    normal_sf asimov_discovery_z poisson_pmf discovery_p_value sidak_p_global_f32
);

printf "normal_sf(3) = %.15g\n",                normal_sf(3);
printf "asimov_discovery_z(10, 100) = %.15g\n", asimov_discovery_z( 10, 100 );
printf "poisson_pmf(10, 3.2) = %.15g\n",        poisson_pmf( 10, 3.2 );
my $observed = discovery_p_value( 10, 3.2 );
printf "discovery_p_value(10, 3.2) = [%.15g, %.15g]\n", @{$observed};
printf "sidak_p_global_f32(0.01, 5) = %.6g\n",          sidak_p_global_f32( 0.01, 5 );

my $success = eval { asimov_discovery_z( 1, 0 ); 1 };
my $error   = $@;
croak 'expected an InvalidInput exception'
    if $success || !ref $error || !$error->isa('Math::RiceMath::PhysStats::Error::InvalidInput');
printf "error: code=%d kind=%d name=%s position=%d field=%s reason=%s\n",
    $error->status, $error->kind, $error->kind_name, $error->position,
    $error->field, $error->reason;
```

<!-- expected output of perl/examples/example.pl -->
```text
normal_sf(3) = 0.00134989803163009
asimov_discovery_z(10, 100) = 0.983991644756941
poisson_pmf(10, 3.2) = 0.00126472006343537
discovery_p_value(10, 3.2) = [0.00176188786818463, 2.91791749450578]
sidak_p_global_f32(0.01, 5) = 0.0490099
error: code=513 kind=1 name=invalid_input position=1 field=b reason=must be above 0
```

The second program shows only the error. It catches the exception with `eval`, and reads two fields of the exception object.

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::PhysStats qw(asimov_discovery_z);

eval { asimov_discovery_z( 5, 0 ); 1 } or do {
    my $error = $@;
    die $error
        if !ref $error || !$error->isa('Math::RiceMath::PhysStats::Error::InvalidInput');
    printf "argument %s: %s\n", $error->field, $error->reason;
};
```

```text
argument b: must be above 0
```

## Functions

All arguments are positional. A call with the wrong number of arguments stops with a text message. A function returns a number, an array reference or a hash reference, as the table shows. An array reference stays a reference, also in list context. The table is the index. Each name links to its section. The names with `_f32` are the single-precision forms.

| Function | Arguments | Result | Section |
|---|---|---|---|
| `normal_sf` | `z` | number | [normal_sf](#normal_sf) |
| `normal_sf_f32` | `z` | number | [normal_sf](#normal_sf) |
| `normal_cdf` | `z` | number | [normal_cdf](#normal_cdf) |
| `normal_cdf_f32` | `z` | number | [normal_cdf](#normal_cdf) |
| `z_from_p` | `p` | number | [z_from_p](#z_from_p) |
| `z_from_p_f32` | `p` | number | [z_from_p](#z_from_p) |
| `poisson_pmf` | `n mu` | number | [poisson_pmf](#poisson_pmf) |
| `poisson_pmf_f32` | `n mu` | number | [poisson_pmf](#poisson_pmf) |
| `poisson_cdf` | `n mu` | number | [poisson_cdf](#poisson_cdf) |
| `poisson_cdf_f32` | `n mu` | number | [poisson_cdf](#poisson_cdf) |
| `poisson_sf` | `n mu` | number | [poisson_sf](#poisson_sf) |
| `poisson_sf_f32` | `n mu` | number | [poisson_sf](#poisson_sf) |
| `upper_limit` | `n cl` | number | [upper_limit](#upper_limit) |
| `upper_limit_f32` | `n cl` | number | [upper_limit](#upper_limit) |
| `lower_limit` | `n cl` | number | [lower_limit](#lower_limit) |
| `lower_limit_f32` | `n cl` | number | [lower_limit](#lower_limit) |
| `central_interval` | `n cl` | `[...]` | [central_interval](#central_interval) |
| `central_interval_f32` | `n cl` | `[...]` | [central_interval](#central_interval) |
| `asimov_discovery_z` | `s b` | number | [asimov_discovery_z](#asimov_discovery_z) |
| `asimov_discovery_z_f32` | `s b` | number | [asimov_discovery_z](#asimov_discovery_z) |
| `asimov_discovery_z_unc` | `s b sigma_b` | number | [asimov_discovery_z_unc](#asimov_discovery_z_unc) |
| `asimov_discovery_z_unc_f32` | `s b sigma_b` | number | [asimov_discovery_z_unc](#asimov_discovery_z_unc) |
| `asimov_exclusion_z` | `s b` | number | [asimov_exclusion_z](#asimov_exclusion_z) |
| `asimov_exclusion_z_f32` | `s b` | number | [asimov_exclusion_z](#asimov_exclusion_z) |
| `discovery_p_value` | `n b` | `[...]` | [discovery_p_value](#discovery_p_value) |
| `discovery_p_value_f32` | `n b` | `[...]` | [discovery_p_value](#discovery_p_value) |
| `lr_discovery_z` | `n b` | number | [lr_discovery_z](#lr_discovery_z) |
| `lr_discovery_z_f32` | `n b` | number | [lr_discovery_z](#lr_discovery_z) |
| `discovery_count` | `b z` | number | [discovery_count](#discovery_count) |
| `discovery_count_f32` | `b z` | number | [discovery_count](#discovery_count) |
| `cls_values` | `n s b` | `[...]` | [cls_values](#cls_values) |
| `cls_values_f32` | `n s b` | `[...]` | [cls_values](#cls_values) |
| `cls_upper_limit` | `n b cl` | number | [cls_upper_limit](#cls_upper_limit) |
| `cls_upper_limit_f32` | `n b cl` | number | [cls_upper_limit](#cls_upper_limit) |
| `cls_expected_limits` | `b cl` | `[...]` | [cls_expected_limits](#cls_expected_limits) |
| `cls_expected_limits_f32` | `b cl` | `[...]` | [cls_expected_limits](#cls_expected_limits) |
| `fc_acceptance` | `mu b cl` | `[...]` | [fc_acceptance](#fc_acceptance) |
| `fc_acceptance_f32` | `mu b cl` | `[...]` | [fc_acceptance](#fc_acceptance) |
| `fc_interval` | `n b cl step mu_max` | `[...]` | [fc_interval](#fc_interval) |
| `fc_interval_f32` | `n b cl step mu_max` | `[...]` | [fc_interval](#fc_interval) |
| `p_value_from_q` | `q` | `{ p => ..., z => ... }` | [p_value_from_q](#p_value_from_q) |
| `p_value_from_q_f32` | `q` | `{ p => ..., z => ... }` | [p_value_from_q](#p_value_from_q) |
| `p_value_q_tilde` | `q mu_over_sigma` | `{ p => ..., z => ... }` | [p_value_q_tilde](#p_value_q_tilde) |
| `p_value_q_tilde_f32` | `q mu_over_sigma` | `{ p => ..., z => ... }` | [p_value_q_tilde](#p_value_q_tilde) |
| `cls_from_q` | `q q_asimov` | number | [cls_from_q](#cls_from_q) |
| `cls_from_q_f32` | `q q_asimov` | number | [cls_from_q](#cls_from_q) |
| `expected_cls_limit` | `sigma cl n_sigma` | number | [expected_cls_limit](#expected_cls_limit) |
| `expected_cls_limit_f32` | `sigma cl n_sigma` | number | [expected_cls_limit](#expected_cls_limit) |
| `li_ma_z` | `n_on n_off alpha` | number | [li_ma_z](#li_ma_z) |
| `li_ma_z_f32` | `n_on n_off alpha` | number | [li_ma_z](#li_ma_z) |
| `onoff_p_bi` | `n_on n_off tau` | number | [onoff_p_bi](#onoff_p_bi) |
| `onoff_p_bi_f32` | `n_on n_off tau` | number | [onoff_p_bi](#onoff_p_bi) |
| `onoff_z_bi` | `n_on n_off tau` | number | [onoff_z_bi](#onoff_z_bi) |
| `onoff_z_bi_f32` | `n_on n_off tau` | number | [onoff_z_bi](#onoff_z_bi) |
| `fc_gauss_acceptance` | `m cl` | `[...]` | [fc_gauss_acceptance](#fc_gauss_acceptance) |
| `fc_gauss_acceptance_f32` | `m cl` | `[...]` | [fc_gauss_acceptance](#fc_gauss_acceptance) |
| `fc_gauss_interval` | `x cl` | `[...]` | [fc_gauss_interval](#fc_gauss_interval) |
| `fc_gauss_interval_f32` | `x cl` | `[...]` | [fc_gauss_interval](#fc_gauss_interval) |
| `fc_gauss_interval_sigma` | `x sigma cl` | `[...]` | [fc_gauss_interval_sigma](#fc_gauss_interval_sigma) |
| `fc_gauss_interval_sigma_f32` | `x sigma cl` | `[...]` | [fc_gauss_interval_sigma](#fc_gauss_interval_sigma) |
| `beta_cdf` | `x a b` | number | [beta_cdf](#beta_cdf) |
| `beta_cdf_f32` | `x a b` | number | [beta_cdf](#beta_cdf) |
| `beta_quantile` | `p a b` | number | [beta_quantile](#beta_quantile) |
| `beta_quantile_f32` | `p a b` | number | [beta_quantile](#beta_quantile) |
| `fraction_interval_bayes` | `k n cl prior_a prior_b` | `[...]` | [fraction_interval_bayes](#fraction_interval_bayes) |
| `fraction_interval_bayes_f32` | `k n cl prior_a prior_b` | `[...]` | [fraction_interval_bayes](#fraction_interval_bayes) |
| `fraction_median_bayes` | `k n prior_a prior_b` | number | [fraction_median_bayes](#fraction_median_bayes) |
| `fraction_median_bayes_f32` | `k n prior_a prior_b` | number | [fraction_median_bayes](#fraction_median_bayes) |
| `fraction_interval_exact` | `k n cl` | `[...]` | [fraction_interval_exact](#fraction_interval_exact) |
| `fraction_interval_exact_f32` | `k n cl` | `[...]` | [fraction_interval_exact](#fraction_interval_exact) |
| `fraction_interval_wilson` | `k n cl` | `[...]` | [fraction_interval_wilson](#fraction_interval_wilson) |
| `fraction_interval_wilson_f32` | `k n cl` | `[...]` | [fraction_interval_wilson](#fraction_interval_wilson) |
| `cash` | `counts model` | number | [cash](#cash) |
| `cash_f32` | `counts model` | number | [cash](#cash) |
| `cstat` | `counts model` | number | [cstat](#cstat) |
| `cstat_f32` | `counts model` | number | [cstat](#cstat) |
| `cstat_expected` | `model` | `[...]` | [cstat_expected](#cstat_expected) |
| `cstat_expected_f32` | `model` | `[...]` | [cstat_expected](#cstat_expected) |
| `wstat` | `on_counts off_counts tau model_signal` | number | [wstat](#wstat) |
| `wstat_f32` | `on_counts off_counts tau model_signal` | number | [wstat](#wstat) |
| `onoff_profile_b` | `n_on n_off tau s` | number | [onoff_profile_b](#onoff_profile_b) |
| `onoff_profile_b_f32` | `n_on n_off tau s` | number | [onoff_profile_b](#onoff_profile_b) |
| `onoff_q` | `n_on n_off tau s` | number | [onoff_q](#onoff_q) |
| `onoff_q_f32` | `n_on n_off tau s` | number | [onoff_q](#onoff_q) |
| `gross_vitells_p_global` | `q n_ref q_ref` | number | [gross_vitells_p_global](#gross_vitells_p_global) |
| `gross_vitells_p_global_f32` | `q n_ref q_ref` | number | [gross_vitells_p_global](#gross_vitells_p_global) |
| `trials_factor` | `q n_ref q_ref` | number | [trials_factor](#trials_factor) |
| `trials_factor_f32` | `q n_ref q_ref` | number | [trials_factor](#trials_factor) |
| `sidak_p_global` | `p_local trials` | number | [sidak_p_global](#sidak_p_global) |
| `sidak_p_global_f32` | `p_local trials` | number | [sidak_p_global](#sidak_p_global) |
| `count_ratio_interval` | `a b exposure_a exposure_b cl method prior_a prior_b` | `{...}` | [count_ratio_interval](#count_ratio_interval) |
| `count_ratio_interval_f32` | `a b exposure_a exposure_b cl method prior_a prior_b` | `{...}` | [count_ratio_interval](#count_ratio_interval) |
| `hardness_ratio_interval` | `hard soft exposure_hard exposure_soft cl method prior_a prior_b` | `{...}` | [hardness_ratio_interval](#hardness_ratio_interval) |
| `hardness_ratio_interval_f32` | `hard soft exposure_hard exposure_soft cl method prior_a prior_b` | `{...}` | [hardness_ratio_interval](#hardness_ratio_interval) |

### `normal_sf`

- **In plain words:** Tells you how likely it is to land at least `z` standard deviations above the middle of a bell curve. You need it to turn a significance into a p-value.

- **Call:** `Math::RiceMath::PhysStats::normal_sf($z)`, or `normal_sf($z)` after `use Math::RiceMath::PhysStats qw(normal_sf);`. Single precision: call `normal_sf_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `number` | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN (not a number). |

- **Result:** Type: a number. The upper-tail probability, from 0 to 1.
- **Errors:** `z` is NaN (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(normal_sf);
  printf "%.10g\n", normal_sf(1.96);
  ```

  ```text
  0.02499789515
  ```

- **Method:** It uses the complementary error function, so small tails stay exact.

### `normal_cdf`

- **In plain words:** Tells you how likely it is to land at most `z` standard deviations above the middle of a bell curve. You need it when you want the lower tail.

- **Call:** `Math::RiceMath::PhysStats::normal_cdf($z)`, or `normal_cdf($z)` after `use Math::RiceMath::PhysStats qw(normal_cdf);`. Single precision: call `normal_cdf_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `number` | standard deviations | the distance from the middle, in standard deviations | Any number that is not NaN. |

- **Result:** Type: a number. The lower-tail probability, from 0 to 1.
- **Errors:** `z` is NaN (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(normal_cdf);
  printf "%.10g\n", normal_cdf(1.96);
  ```

  ```text
  0.9750021049
  ```

- **Method:** It uses the error function.

### `z_from_p`

- **In plain words:** Tells you how many standard deviations a p-value is worth. You need it to report a rare result as a significance.

- **Call:** `Math::RiceMath::PhysStats::z_from_p($p)`, or `z_from_p($p)` after `use Math::RiceMath::PhysStats qw(z_from_p);`. Single precision: call `z_from_p_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | none | the p-value (a probability) | At least the smallest normal number of the type, and below 1. |

- **Result:** Type: a number. The significance `z`, in standard deviations.
- **Errors:** `p` is not finite, is 0 or negative, is too small for the type, or is 1 or more (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(z_from_p);
  printf "%.10g\n", z_from_p(0.025);
  ```

  ```text
  1.959963985
  ```

- **Method:** It finds the inverse of the upper tail with a first guess and then a few correction steps.

### `poisson_pmf`

- **In plain words:** Tells you how likely it is to count exactly `n` events when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `Math::RiceMath::PhysStats::poisson_pmf($n, $mu)`, or `poisson_pmf($n, $mu)` after `use Math::RiceMath::PhysStats qw(poisson_pmf);`. Single precision: call `poisson_pmf_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `mu` | `number` | expected count | the expected number of events | A finite number from 0 to 10,000,000. |

- **Result:** Type: a number. The probability of exactly `n` events, from 0 to 1.
- **Errors:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(poisson_pmf);
  printf "%.10g\n", poisson_pmf(3, 2.5);
  ```

  ```text
  0.2137630172
  ```

- **Method:** It works in logarithms, so large counts do not overflow.

### `poisson_cdf`

- **In plain words:** Tells you how likely it is to count `n` events or fewer when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `Math::RiceMath::PhysStats::poisson_cdf($n, $mu)`, or `poisson_cdf($n, $mu)` after `use Math::RiceMath::PhysStats qw(poisson_cdf);`. Single precision: call `poisson_cdf_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `mu` | `number` | expected count | the expected number of events | A finite number from 0 to 10,000,000. |

- **Result:** Type: a number. The probability of `n` events or fewer, from 0 to 1.
- **Errors:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(poisson_cdf);
  printf "%.10g\n", poisson_cdf(3, 2.5);
  ```

  ```text
  0.7575761331
  ```

- **Method:** It sums the terms outward from the largest term. It uses the lower tail when `n` is below `mu`, and 1 minus the upper tail otherwise.

### `poisson_sf`

- **In plain words:** Tells you how likely it is to count `n` events or more when you expect `mu`. You need it to judge a count against a known average.

- **Call:** `Math::RiceMath::PhysStats::poisson_sf($n, $mu)`, or `poisson_sf($n, $mu)` after `use Math::RiceMath::PhysStats qw(poisson_sf);`. Single precision: call `poisson_sf_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `mu` | `number` | expected count | the expected number of events | A finite number from 0 to 10,000,000. |

- **Result:** Type: a number. The probability of `n` events or more, from 0 to 1.
- **Errors:** `n` is above 1,000,000, or `mu` is negative, not finite or above 10,000,000 (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(poisson_sf);
  printf "%.10g\n", poisson_sf(3, 2.5);
  ```

  ```text
  0.4561868841
  ```

- **Method:** It uses the upper tail directly, so a small tail keeps its digits.

### `upper_limit`

- **In plain words:** Tells you the largest average that still fits a count of `n` events at your confidence level. You need it when you saw few events and want a ceiling.

- **Call:** `Math::RiceMath::PhysStats::upper_limit($n, $cl)`, or `upper_limit($n, $cl)` after `use Math::RiceMath::PhysStats qw(upper_limit);`. Single precision: call `upper_limit_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: a number. The upper limit of the mean, as an expected count.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(upper_limit);
  printf "%.10g\n", upper_limit(3, 0.9);
  ```

  ```text
  6.680783068
  ```

- **Method:** It solves for the mean whose lower tail equals `1 - cl`.

### `lower_limit`

- **In plain words:** Tells you the smallest average that still fits a count of `n` events at your confidence level. You need it when you want a floor.

- **Call:** `Math::RiceMath::PhysStats::lower_limit($n, $cl)`, or `lower_limit($n, $cl)` after `use Math::RiceMath::PhysStats qw(lower_limit);`. Single precision: call `lower_limit_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: a number. The lower limit of the mean, as an expected count. It is 0 when `n` is 0.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(lower_limit);
  printf "%.10g\n", lower_limit(3, 0.9);
  ```

  ```text
  1.102065328
  ```

- **Method:** It solves for the mean whose upper tail equals `1 - cl`.

### `central_interval`

- **In plain words:** Gives you a low and a high value for the average that fit a count of `n` events. You need it for a two-sided range.

- **Call:** `Math::RiceMath::PhysStats::central_interval($n, $cl)`, or `central_interval($n, $cl)` after `use Math::RiceMath::PhysStats qw(central_interval);`. Single precision: call `central_interval_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: an array reference of 2 numbers. A pair `[low, high]` of expected counts.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(central_interval);
  my $result = central_interval(3, 0.9);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  [0.8176914472 7.753656528]
  ```

- **Method:** It puts half of the missing probability in each tail.

### `asimov_discovery_z`

- **In plain words:** Tells you how strong a signal of size `s` over a background `b` will look on average. You need it to plan an experiment.

- **Call:** `Math::RiceMath::PhysStats::asimov_discovery_z($s, $b)`, or `asimov_discovery_z($s, $b)` after `use Math::RiceMath::PhysStats qw(asimov_discovery_z);`. Single precision: call `asimov_discovery_z_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `number` | none | the expected background count | A finite number above 0. |

- **Result:** Type: a number. The expected discovery significance, in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or `s / b` is not finite. To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(asimov_discovery_z);
  printf "%.10g\n", asimov_discovery_z(5.0, 10.0);
  ```

  ```text
  1.471038152
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `asimov_discovery_z_unc`

- **In plain words:** Does the same as `asimov_discovery_z`, and also counts the doubt about the background. You need it when you know `b` only roughly.

- **Call:** `Math::RiceMath::PhysStats::asimov_discovery_z_unc($s, $b, $sigma_b)`, or `asimov_discovery_z_unc($s, $b, $sigma_b)` after `use Math::RiceMath::PhysStats qw(asimov_discovery_z_unc);`. Single precision: call `asimov_discovery_z_unc_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `number` | none | the expected background count | A finite number above 0. |
  | `sigma_b` | `number` | none | the uncertainty of the background count | A finite number, 0 or more. |

- **Result:** Type: a number. The expected discovery significance, in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(asimov_discovery_z_unc);
  printf "%.10g\n", asimov_discovery_z_unc(5.0, 10.0, 2.0);
  ```

  ```text
  1.217144952
  ```

- **Method:** It uses the Asimov data set with a Gaussian background constraint. With `sigma_b` of 0 it gives the plain result.

### `asimov_exclusion_z`

- **In plain words:** Tells you how strongly an experiment can rule out a signal of size `s` over a background `b`. You need it to plan a limit search.

- **Call:** `Math::RiceMath::PhysStats::asimov_exclusion_z($s, $b)`, or `asimov_exclusion_z($s, $b)` after `use Math::RiceMath::PhysStats qw(asimov_exclusion_z);`. Single precision: call `asimov_exclusion_z_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `number` | none | the expected background count | A finite number above 0. |

- **Result:** Type: a number. The expected exclusion significance, in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or `s / b` is not finite. To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(asimov_exclusion_z);
  printf "%.10g\n", asimov_exclusion_z(5.0, 10.0);
  ```

  ```text
  1.375026486
  ```

- **Method:** It uses the Asimov data set in the profile likelihood ratio.

### `discovery_p_value`

- **In plain words:** Tells you how likely it is that the background alone gives `n` events or more. You need it to say how surprising your count is.

- **Call:** `Math::RiceMath::PhysStats::discovery_p_value($n, $b)`, or `discovery_p_value($n, $b)` after `use Math::RiceMath::PhysStats qw(discovery_p_value);`. Single precision: call `discovery_p_value_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 1 to 1,000,000. |
  | `b` | `number` | none | the expected background count | A finite number above 0, up to 10,000,000. |

- **Result:** Type: an array reference of 2 numbers. A pair `[p, z]`: the p-value, and the same result as a significance in standard deviations.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the p-value is too small for the type or is not below 1 (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(discovery_p_value);
  my $result = discovery_p_value(15, 10.0);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  [0.08345847293 1.38217835]
  ```

- **Method:** It sums the Poisson upper tail and then converts it with `z_from_p`.

### `lr_discovery_z`

- **In plain words:** Tells you the significance of `n` events over a background `b` by the likelihood ratio. You need it for a quick, smooth significance.

- **Call:** `Math::RiceMath::PhysStats::lr_discovery_z($n, $b)`, or `lr_discovery_z($n, $b)` after `use Math::RiceMath::PhysStats qw(lr_discovery_z);`. Single precision: call `lr_discovery_z_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `b` | `number` | none | the expected background count | A finite number above 0, up to 10,000,000. |

- **Result:** Type: a number. The significance in standard deviations. It is negative when `n` is below `b`.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(lr_discovery_z);
  printf "%.10g\n", lr_discovery_z(15, 10.0);
  ```

  ```text
  1.471038152
  ```

- **Method:** It uses the signed square root of the likelihood ratio test statistic.

### `discovery_count`

- **In plain words:** Tells you the smallest count that would be a discovery at significance `z` over a background `b`. You need it to know how many events you must see.

- **Call:** `Math::RiceMath::PhysStats::discovery_count($b, $z)`, or `discovery_count($b, $z)` after `use Math::RiceMath::PhysStats qw(discovery_count);`. Single precision: call `discovery_count_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `number` | none | the expected background count | A finite number above 0, up to 10,000,000. |
  | `z` | `number` | standard deviations | the significance you want, in standard deviations | A finite number above 0. |

- **Result:** Type: an integer. The smallest whole count that reaches the significance.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the count would pass 1,000,000 (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(discovery_count);
  printf "%d\n", discovery_count(10.0, 3.0);
  ```

  ```text
  22
  ```

- **Method:** It searches for the first count whose upper tail is as small as the tail of `z`.

### `cls_values`

- **In plain words:** Tells you how well the data fits a signal of size `s` over a background `b`, for a count of `n`. You need it to test one proposed signal.

- **Call:** `Math::RiceMath::PhysStats::cls_values($n, $s, $b)`, or `cls_values($n, $s, $b)` after `use Math::RiceMath::PhysStats qw(cls_values);`. Single precision: call `cls_values_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `s` | `number` | none | the expected signal count | A finite number, 0 or more. |
  | `b` | `number` | expected count | the expected background count | A finite number from 0 to 10,000,000. |

- **Result:** Type: an array reference of 3 numbers. Three values `[CLs+b, CLb, CLs]`. They are probabilities, from 0 to 1, and `CLs` is the first divided by the second.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or `CLb` is too small for the type (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(cls_values);
  my $result = cls_values(3, 5.0, 2.0);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  [0.08176541624 0.8571234605 0.09539514436]
  ```

- **Method:** It takes Poisson lower-tail sums and divides them.

### `cls_upper_limit`

- **In plain words:** Tells you the largest signal that the data still allows, when you counted `n` events over a background `b`. You need it to publish a limit.

- **Call:** `Math::RiceMath::PhysStats::cls_upper_limit($n, $b, $cl)`, or `cls_upper_limit($n, $b, $cl)` after `use Math::RiceMath::PhysStats qw(cls_upper_limit);`. Single precision: call `cls_upper_limit_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `b` | `number` | expected count | the expected background count | A finite number from 0 to 10,000,000. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: a number. The upper limit of the signal, as an expected count.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the search for the root fails (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(cls_upper_limit);
  printf "%.10g\n", cls_upper_limit(3, 2.0, 0.95);
  ```

  ```text
  5.983455509
  ```

- **Method:** It solves `CLs = 1 - cl` for the signal with a root finder.

### `cls_expected_limits`

- **In plain words:** Tells you the limits that you expect to get when only the background is present. You need it to plan a search or to draw the expected band.

- **Call:** `Math::RiceMath::PhysStats::cls_expected_limits($b, $cl)`, or `cls_expected_limits($b, $cl)` after `use Math::RiceMath::PhysStats qw(cls_expected_limits);`. Single precision: call `cls_expected_limits_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `number` | none | the expected background count | A finite number above 0, up to 10,000,000. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: an array reference of 5 numbers. Five limits as expected counts, from the lowest band to the highest band, with the median in the middle.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or a quantile count passes 1,000,000 or the root search fails (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(cls_expected_limits);
  my $result = cls_expected_limits(2.0, 0.95);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  [2.995732274 3.816460305 4.823656534 5.983455509 8.54172183]
  ```

- **Method:** It finds the counts at the band edges of the background-only Poisson and solves the limit for each.

### `fc_acceptance`

- **In plain words:** Tells you which counts the method accepts when the true signal is `mu`. You need it to build the acceptance band, one signal value at a time.

- **Call:** `Math::RiceMath::PhysStats::fc_acceptance($mu, $b, $cl)`, or `fc_acceptance($mu, $b, $cl)` after `use Math::RiceMath::PhysStats qw(fc_acceptance);`. Single precision: call `fc_acceptance_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mu` | `number` | expected count | the signal mean you test | A finite number from 0 to 10,000,000. |
  | `b` | `number` | expected count | the expected background count | A finite number from 0 to 10,000,000. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |

- **Result:** Type: an array reference of 2 integers. A pair `[low, high]` of whole counts. Counts between them are accepted.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). The sum `mu + b` must also be at most 10,000,000. To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fc_acceptance);
  my $result = fc_acceptance(2.0, 1.0, 0.9);
  printf "[%s]\n", join q{ }, map { sprintf q{%d}, $_ } @{$result};
  ```

  ```text
  [1 6]
  ```

- **Method:** It ranks counts by the likelihood ratio and adds them until the level is reached.

### `fc_interval`

- **In plain words:** Gives you the range of signal values that fit your count `n` over a background `b`. You need it to report a signal with a proper range.

- **Call:** `Math::RiceMath::PhysStats::fc_interval($n, $b, $cl, $step, $mu_max)`, or `fc_interval($n, $b, $cl, $step, $mu_max)` after `use Math::RiceMath::PhysStats qw(fc_interval);`. Single precision: call `fc_interval_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `integer` | none | the number of events you counted | A whole number, 0 to 1,000,000. |
  | `b` | `number` | expected count | the expected background count | A finite number from 0 to 10,000,000. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |
  | `step` | `number` | none | the spacing of the signal values to try | A finite number above 0. |
  | `mu_max` | `number` | none | the largest signal value to try | A finite number, 0 or more. `mu_max / step` must be at most 1,000,000. |

- **Result:** Type: an array reference of 2 numbers. A pair `[low, high]` of signal values on the grid.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fc_interval);
  my $result = fc_interval(3, 1.0, 0.9, 0.01, 15.0);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  [0.11 6.42]
  ```

- **Method:** It tests each grid value with `fc_acceptance` and keeps the first and last that accept `n`.

### `p_value_from_q`

- **In plain words:** Turns a test statistic `q` into a p-value and a significance. You need it when your fit program gives you `q`.

- **Call:** `Math::RiceMath::PhysStats::p_value_from_q($q)`, or `p_value_from_q($q)` after `use Math::RiceMath::PhysStats qw(p_value_from_q);`. Single precision: call `p_value_from_q_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | the test statistic | A finite number, 0 or more. |

- **Result:** Type: a hash reference with the keys `p` and `z`. A pair `[p, z]`: the p-value and the significance in standard deviations. Key `p` is the p-value. Key `z` is the significance.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(p_value_from_q);
  my $result = p_value_from_q(9.0);
  printf "p = %.10g, z = %.10g\n", @{$result}{qw(p z)};
  ```

  ```text
  p = 0.001349898032, z = 3
  ```

- **Method:** It uses `z = sqrt(q)` and the Gaussian upper tail.

### `p_value_q_tilde`

- **In plain words:** Does the same for the one-sided limit statistic, which cannot go below zero signal. You need it when the signal must be positive.

- **Call:** `Math::RiceMath::PhysStats::p_value_q_tilde($q, $mu_over_sigma)`, or `p_value_q_tilde($q, $mu_over_sigma)` after `use Math::RiceMath::PhysStats qw(p_value_q_tilde);`. Single precision: call `p_value_q_tilde_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | the test statistic | A finite number, 0 or more. |
  | `mu_over_sigma` | `number` | none | the tested signal divided by its spread | A finite number above 0. |

- **Result:** Type: a hash reference with the keys `p` and `z`. A pair `[p, z]`: the p-value and the significance in standard deviations. Key `p` is the p-value. Key `z` is the significance.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(p_value_q_tilde);
  my $result = p_value_q_tilde(9.0, 1.5);
  printf "p = %.10g, z = %.10g\n", @{$result}{qw(p z)};
  ```

  ```text
  p = 8.84172852e-05, z = 3.75
  ```

- **Method:** It uses the asymptotic formula with a boundary at zero signal.

### `cls_from_q`

- **In plain words:** Gives you CLs from the test statistic of your data and the test statistic of the Asimov data. You need it to set a limit without trial experiments.

- **Call:** `Math::RiceMath::PhysStats::cls_from_q($q, $q_asimov)`, or `cls_from_q($q, $q_asimov)` after `use Math::RiceMath::PhysStats qw(cls_from_q);`. Single precision: call `cls_from_q_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | the test statistic of the data | A finite number, 0 or more. |
  | `q_asimov` | `number` | none | the test statistic of the Asimov data | A finite number, 0 or more. |

- **Result:** Type: a number. CLs, a number from 0 to 1.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(cls_from_q);
  printf "%.10g\n", cls_from_q(4.0, 6.0);
  ```

  ```text
  0.03378092986
  ```

- **Method:** It divides the two Gaussian tails of the asymptotic formulas.

### `expected_cls_limit`

- **In plain words:** Tells you the limit that you expect, at a chosen band, from the spread of the signal estimate. You need it to draw the expected band of a limit.

- **Call:** `Math::RiceMath::PhysStats::expected_cls_limit($sigma, $cl, $n_sigma)`, or `expected_cls_limit($sigma, $cl, $n_sigma)` after `use Math::RiceMath::PhysStats qw(expected_cls_limit);`. Single precision: call `expected_cls_limit_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | `number` | none | the spread of the signal estimate | A finite number above 0. |
  | `cl` | `number` | fraction | the confidence level, as a fraction (0.9 means 90 percent) | A finite number above 0 and below 1. |
  | `n_sigma` | `number` | standard deviations | the band, in standard deviations from the median (0 is the median) | A finite number. |

- **Result:** Type: a number. The expected limit, in the unit of `sigma`.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the p-value is outside the normal range (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(expected_cls_limit);
  printf "%.10g\n", expected_cls_limit(1.0, 0.95, 0.0);
  ```

  ```text
  1.959963985
  ```

- **Method:** It uses the closed asymptotic formula `sigma * (z + n_sigma)`.

### `li_ma_z`

- **In plain words:** Tells you how strong a signal looks when you count `n_on` events in the signal region and `n_off` in the control region. You need it in gamma-ray astronomy and similar searches.

- **Call:** `Math::RiceMath::PhysStats::li_ma_z($n_on, $n_off, $alpha)`, or `li_ma_z($n_on, $n_off, $alpha)` after `use Math::RiceMath::PhysStats qw(li_ma_z);`. Single precision: call `li_ma_z_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `integer` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `n_off` | `integer` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `alpha` | `number` | none | the ratio of the exposure of the signal region to that of the control region | A finite number above 0. |

- **Result:** Type: a number. The significance in standard deviations. It is 0 when both counts are 0.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(li_ma_z);
  printf "%.10g\n", li_ma_z(30, 100, 0.2);
  ```

  ```text
  1.875313971
  ```

- **Method:** It uses the signed square root of the likelihood ratio, as Li and Ma describe.

### `onoff_profile_b`

- **In plain words:** Tells you the best fit for the background when the signal is fixed to `s`. You need it as a step in an on/off fit.

- **Call:** `Math::RiceMath::PhysStats::onoff_profile_b($n_on, $n_off, $tau, $s)`, or `onoff_profile_b($n_on, $n_off, $tau, $s)` after `use Math::RiceMath::PhysStats qw(onoff_profile_b);`. Single precision: call `onoff_profile_b_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `integer` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `n_off` | `integer` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |
  | `s` | `number` | none | the fixed signal count | A finite number, 0 or more. |

- **Result:** Type: a number. The fitted background in the signal region, as an expected count.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the result is not finite (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(onoff_profile_b);
  printf "%.10g\n", onoff_profile_b(30, 100, 5.0, 8.0);
  ```

  ```text
  20.25077638
  ```

- **Method:** It solves a quadratic equation in closed form.

### `onoff_q`

- **In plain words:** Gives you the test statistic for a signal `s` in an on/off search. You need it to test one signal value.

- **Call:** `Math::RiceMath::PhysStats::onoff_q($n_on, $n_off, $tau, $s)`, or `onoff_q($n_on, $n_off, $tau, $s)` after `use Math::RiceMath::PhysStats qw(onoff_q);`. Single precision: call `onoff_q_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `integer` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `n_off` | `integer` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |
  | `s` | `number` | none | the signal count to test | A finite number, 0 or more. |

- **Result:** Type: a number. The test statistic `q`, 0 or more.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the result is not finite (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(onoff_q);
  printf "%.10g\n", onoff_q(30, 100, 5.0, 8.0);
  ```

  ```text
  0.1217312748
  ```

- **Method:** It compares the likelihood at the fitted background with the best fit.

### `onoff_p_bi`

- **In plain words:** Gives you the binomial p-value of an on/off count. You need it when the control region has few events.

- **Call:** `Math::RiceMath::PhysStats::onoff_p_bi($n_on, $n_off, $tau)`, or `onoff_p_bi($n_on, $n_off, $tau)` after `use Math::RiceMath::PhysStats qw(onoff_p_bi);`. Single precision: call `onoff_p_bi_f32(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `integer` | none | the count in the signal region | A whole number, 0 to 1,000,000. |
  | `n_off` | `integer` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |

- **Result:** Type: a number. The p-value in 0 to 1. For `n_on = 0` it is 1.
- **Errors:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or the incomplete beta function has no value (`Error::NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(onoff_p_bi);
  printf "%.10g\n", onoff_p_bi(10, 5, 2.0);
  ```

  ```text
  0.00850427144
  ```

- **Method:** It evaluates the regularised incomplete beta function `I_rho(n_on, 1 + n_off)`.

### `onoff_z_bi`

- **In plain words:** Gives you the significance of an on/off count from the binomial p-value. You need it when the control region has few events.

- **Call:** `Math::RiceMath::PhysStats::onoff_z_bi($n_on, $n_off, $tau)`, or `onoff_z_bi($n_on, $n_off, $tau)` after `use Math::RiceMath::PhysStats qw(onoff_z_bi);`. Single precision: call `onoff_z_bi_f32(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_on` | `integer` | none | the count in the signal region | A whole number, 1 to 1,000,000. |
  | `n_off` | `integer` | none | the count in the control region | A whole number, 0 to 1,000,000. |
  | `tau` | `number` | none | the ratio of the control exposure to the signal exposure | A finite number above 0. |

- **Result:** Type: a number. The significance in standard deviations. It is negative when the p-value is above 1/2.
- **Errors:** `n_on` or `n_off` is above 1,000,000, or `tau` is not above 0 or not finite (`Error::InvalidInput`), or `n_on` is 0 or the smaller tail is below the smallest normal number of the type (`Error::NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(onoff_z_bi);
  printf "%.10g\n", onoff_z_bi(10, 5, 2.0);
  ```

  ```text
  2.386523012
  ```

- **Method:** It calls [onoff_p_bi](#onoff_p_bi) and converts the p-value with the normal quantile.

### `fc_gauss_acceptance`

- **In plain words:** Gives you the range of measured values that Feldman and Cousins accept for a mean that cannot be negative. You need it to check the coverage of the interval.

- **Call:** `Math::RiceMath::PhysStats::fc_gauss_acceptance($m, $cl)`, or `fc_gauss_acceptance($m, $cl)` after `use Math::RiceMath::PhysStats qw(fc_gauss_acceptance);`. Single precision: call `fc_gauss_acceptance_f32(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `number` | none | the true mean | A finite number, 0 or more. |
  | `cl` | `number` | none | the confidence level | A finite number above 0 and below 1. |

- **Result:** Type: an array reference of 2 numbers. A pair `[x1, x2]` of the same type, the lowest and the highest accepted value. At `m = 0` and `cl` above 1/2 the lower end is minus infinity.
- **Errors:** `m` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type (`Error::NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fc_gauss_acceptance);
  my $result = fc_gauss_acceptance(1.0, 0.9);
  printf "%s\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  -0.7312508088 2.569235998
  ```

- **Method:** It builds the range from the order rule `R = exp(-(x - m)^2/2) / exp(-(x - max(0, x))^2/2)`.

### `fc_gauss_interval`

- **In plain words:** Gives you the confidence interval of a mean that cannot be negative, from one measured value with standard deviation 1. You need it for a limit near the physical boundary at 0.

- **Call:** `Math::RiceMath::PhysStats::fc_gauss_interval($x, $cl)`, or `fc_gauss_interval($x, $cl)` after `use Math::RiceMath::PhysStats qw(fc_gauss_interval);`. Single precision: call `fc_gauss_interval_f32(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the measured value | A finite number of any sign. |
  | `cl` | `number` | none | the confidence level | A finite number above 0 and below 1. |

- **Result:** Type: an array reference of 2 numbers. A pair `[lo, hi]` of the same type, in the units of the standard deviation. `lo` is 0 when no mean below `hi` is excluded.
- **Errors:** `x` or `cl` is outside its limits or is not a finite number (`Error::InvalidInput`), or `cl` is too near 1 for the type, or `x` lies in no acceptance range (`Error::NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fc_gauss_interval);
  my $result = fc_gauss_interval(1.0, 0.9);
  printf "%s\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  0 2.644853627
  ```

- **Method:** It solves for the two means where `x` is at the end of the acceptance range, with a bracket.

### `fc_gauss_interval_sigma`

- **In plain words:** Gives you the interval of a mean that cannot be negative, for a measured value with standard deviation `sigma`. You need it when the value is not in units of its standard deviation.

- **Call:** `Math::RiceMath::PhysStats::fc_gauss_interval_sigma($x, $sigma, $cl)`, or `fc_gauss_interval_sigma($x, $sigma, $cl)` after `use Math::RiceMath::PhysStats qw(fc_gauss_interval_sigma);`. Single precision: call `fc_gauss_interval_sigma_f32(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | the measured value | A finite number of any sign. |
  | `sigma` | `number` | none | the standard deviation of the measurement | A finite number above 0. |
  | `cl` | `number` | none | the confidence level | A finite number above 0 and below 1. |

- **Result:** Type: an array reference of 2 numbers. A pair `[lo, hi]` of the same type, in the unit of `x`.
- **Errors:** an input is outside its limits or is not a finite number (`Error::InvalidInput`), or the result is not finite or has no value as for [fc_gauss_interval](#fc_gauss_interval) (`Error::NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fc_gauss_interval_sigma);
  my $result = fc_gauss_interval_sigma(2.0, 2.0, 0.9);
  printf "%s\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$result};
  ```

  ```text
  0 5.289707254
  ```

- **Method:** It scales the value, calls the interval for standard deviation 1, and scales the result back.

### `gross_vitells_p_global`

- **In plain words:** Tells you the chance that a peak this high shows up anywhere in your search range. You need it when you scan one parameter, such as a mass.

- **Call:** `Math::RiceMath::PhysStats::gross_vitells_p_global($q, $n_ref, $q_ref)`, or `gross_vitells_p_global($q, $n_ref, $q_ref)` after `use Math::RiceMath::PhysStats qw(gross_vitells_p_global);`. Single precision: call `gross_vitells_p_global_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | the test statistic of the peak | A finite number, 0 or more. |
  | `n_ref` | `number` | none | the expected number of up-crossings at the level `q_ref` | A finite number, 0 or more. |
  | `q_ref` | `number` | none | the reference level | A finite number, 0 or more. |

- **Result:** Type: a number. The global p-value bound. It is not cut at 1.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the result is not finite (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(gross_vitells_p_global);
  printf "%.10g\n", gross_vitells_p_global(9.0, 2.0, 1.0);
  ```

  ```text
  0.03798117581
  ```

- **Method:** It adds the local tail to the up-crossing term of Gross and Vitells.

### `trials_factor`

- **In plain words:** Tells you how many times larger the global p-value is than the local one. You need it to say how big the look-elsewhere effect is.

- **Call:** `Math::RiceMath::PhysStats::trials_factor($q, $n_ref, $q_ref)`, or `trials_factor($q, $n_ref, $q_ref)` after `use Math::RiceMath::PhysStats qw(trials_factor);`. Single precision: call `trials_factor_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | the test statistic of the peak | A finite number, 0 or more. |
  | `n_ref` | `number` | none | the expected number of up-crossings at the level `q_ref` | A finite number, 0 or more. |
  | `q_ref` | `number` | none | the reference level | A finite number, 0 or more. |

- **Result:** Type: a number. The ratio of the global p-value to the local p-value.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause), or the local p-value is too small for the type (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::NoValue`). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(trials_factor);
  printf "%.10g\n", trials_factor(9.0, 2.0, 1.0);
  ```

  ```text
  28.1363295
  ```

- **Method:** It divides `gross_vitells_p_global` by the local p-value.

### `sidak_p_global`

- **In plain words:** Tells you the chance that at least one of several independent trials gives a p-value this small. You need it when you ran a known number of separate tests.

- **Call:** `Math::RiceMath::PhysStats::sidak_p_global($p_local, $trials)`, or `sidak_p_global($p_local, $trials)` after `use Math::RiceMath::PhysStats qw(sidak_p_global);`. Single precision: call `sidak_p_global_f32(...)`. It rounds each number argument to a C `float` and returns the result widened to a Perl number. Counts stay `uint32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p_local` | `number` | none | the local p-value | A finite number from 0 to 1. |
  | `trials` | `number` | none | the number of independent trials | A finite number, 1 or more. |

- **Result:** Type: a number. The global p-value, from 0 to 1.
- **Errors:** an input is outside its allowed range or is not a finite number (it gives an exception object of the class `Math::RiceMath::PhysStats::Error::InvalidInput`. Its `field` and `reason` methods name the argument and the cause). To correct it, change the argument so that it is inside the limits in the Inputs table.
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(sidak_p_global);
  printf "%.10g\n", sidak_p_global(0.01, 5.0);
  ```

  ```text
  0.0490099501
  ```

- **Method:** It computes `1 - (1 - p_local)^trials` in a way that keeps small values exact.

### `beta_cdf`

- **In plain words:** Gives you the chance that a beta-distributed number is at most `x`. You need it for the posterior of a fraction.

- **Call:** `beta_cdf($x, $a, $b)` after `use Math::RiceMath::PhysStats qw(beta_cdf);`. Single precision: call `beta_cdf_f32(...)`.
- **Inputs:** `x` is a number from 0 to 1. `a` and `b` are the two shapes: finite, above 0, at most 2,000,000.
- **Result:** Type: a number from 0 to 1. The regularized incomplete beta function.
- **Errors:** an input is outside its allowed range (`Math::RiceMath::PhysStats::Error::InvalidInput`), or the series does not converge (`Math::RiceMath::PhysStats::Error::NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(beta_cdf);
  printf "%.10g\n", beta_cdf(0.9, 50, 5);
  ```

  ```text
  0.3614471397
  ```

- **Method:** It sums a continued fraction and uses the mirror form for large `x`.

### `beta_quantile`

- **In plain words:** Gives you the `x` where the beta chance reaches `p`. You need it for the ends of an interval.

- **Call:** `beta_quantile($p, $a, $b)` after `use Math::RiceMath::PhysStats qw(beta_quantile);`. Single precision: call `beta_quantile_f32(...)`.
- **Inputs:** `p` is a probability above 0 and below 1. `a` and `b` are the two shapes: above 0, at most 2,000,000.
- **Result:** Type: a number. The smallest `x` with `beta_cdf(x, a, b) >= p`.
- **Errors:** an input is outside its allowed range (`InvalidInput`), or the result is below the smallest normal number (`NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(beta_quantile);
  printf "%.10g\n", beta_quantile(0.1587, 3, 7);
  ```

  ```text
  0.1581428794
  ```

- **Method:** It halves the range 0 to 1 until no float lies between the ends.

### `fraction_interval_bayes`

- **In plain words:** Gives you the range of a fraction from the Bayesian posterior. You need it for an efficiency with few trials.

- **Call:** `fraction_interval_bayes($k, $n, $cl, $prior_a, $prior_b)` after `use Math::RiceMath::PhysStats qw(fraction_interval_bayes);`. Single precision: call `fraction_interval_bayes_f32(...)`. Counts stay `uint32`.
- **Inputs:** `k` is the number of successes, a whole number from 0 to `n`. `n` is the number of trials, from 1 to 1,000,000. `cl` is above 0 and below 1. `prior_a` and `prior_b` are above 0, at most 1,000,000. Use 1 and 1 for the uniform prior.
- **Result:** Type: an array reference of 2 numbers, `[low, high]`, from 0 to 1.
- **Errors:** an input is outside its allowed range (`InvalidInput`), or a quantile has no value (`NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fraction_interval_bayes);
  my $r = fraction_interval_bayes(3, 10, 0.9, 1, 1);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$r};
  ```

  ```text
  [0.1350754729 0.5643741883]
  ```

- **Method:** It takes the quantiles at `alpha/2` and `1 - alpha/2` of the Beta(k + prior_a, n - k + prior_b) posterior.

### `fraction_median_bayes`

- **In plain words:** Gives you the middle value of the posterior of a fraction. You need it as a point estimate when `k` is 0 or `n`.

- **Call:** `fraction_median_bayes($k, $n, $prior_a, $prior_b)` after `use Math::RiceMath::PhysStats qw(fraction_median_bayes);`. Single precision: call `fraction_median_bayes_f32(...)`. Counts stay `uint32`.
- **Inputs:** `k` is a whole number from 0 to `n`. `n` is from 1 to 1,000,000. `prior_a` and `prior_b` are above 0, at most 1,000,000.
- **Result:** Type: a number from 0 to 1.
- **Errors:** an input is outside its allowed range (`InvalidInput`), or the quantile has no value (`NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fraction_median_bayes);
  printf "%.10g\n", fraction_median_bayes(7, 30, 1, 1);
  ```

  ```text
  0.2447417256
  ```

- **Method:** It is the quantile at 1/2 of the posterior of `fraction_interval_bayes`.

### `fraction_interval_exact`

- **In plain words:** Gives you the Clopper-Pearson range of a fraction. You need it when the range must cover the true value at least `cl` of the time.

- **Call:** `fraction_interval_exact($k, $n, $cl)` after `use Math::RiceMath::PhysStats qw(fraction_interval_exact);`. Single precision: call `fraction_interval_exact_f32(...)`. Counts stay `uint32`.
- **Inputs:** `k` is a whole number from 0 to `n`. `n` is from 1 to 1,000,000. `cl` is above 0 and below 1.
- **Result:** Type: an array reference of 2 numbers, `[low, high]`, from 0 to 1.
- **Errors:** an input is outside its allowed range (`InvalidInput`), or a quantile has no value (`NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fraction_interval_exact);
  my $r = fraction_interval_exact(3, 10, 0.9);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$r};
  ```

  ```text
  [0.08726443391 0.6066242161]
  ```

- **Method:** It uses the beta quantiles `beta_quantile(alpha/2, k, n-k+1)` and `beta_quantile(1 - alpha/2, k+1, n-k)`.

### `fraction_interval_wilson`

- **In plain words:** Gives you the Wilson score range of a fraction. You need a quick range that stays inside 0 to 1.

- **Call:** `fraction_interval_wilson($k, $n, $cl)` after `use Math::RiceMath::PhysStats qw(fraction_interval_wilson);`. Single precision: call `fraction_interval_wilson_f32(...)`. Counts stay `uint32`.
- **Inputs:** `k` is a whole number from 0 to `n`. `n` is from 1 to 1,000,000. `cl` is above 0 and below 1.
- **Result:** Type: an array reference of 2 numbers, `[low, high]`, from 0 to 1.
- **Errors:** an input is outside its allowed range (`InvalidInput`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(fraction_interval_wilson);
  my $r = fraction_interval_wilson(10, 10, 0.95);
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$r};
  ```

  ```text
  [0.7224672001 1]
  ```

- **Method:** It solves `(k/n - p)^2 = z^2 p (1-p) / n` for `p`.

### `cash`

- **In plain words:** Gives you the Cash statistic of counts against a model. You need it to fit a model to binned counts.

- **Call:** `cash($counts, $model)` after `use Math::RiceMath::PhysStats qw(cash);`. Single precision: call `cash_f32(...)`. Both arguments are array references of the same length.
- **Inputs:** `counts` is a list of whole numbers, each 0 to 1,000,000, at least 1 bin. `model` is the expected count per bin, each 0 to 10,000,000.
- **Result:** Type: a number. `C = 2 sum (m - n ln m)`.
- **Errors:** an input is outside its allowed range, or the lists differ in length (`InvalidInput`, with the field `counts` or `model`), or a bin has `m = 0` with `n` above 0 (`NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(cash);
  printf "%.10g\n", cash( [ 3, 0, 12, 5 ], [ 2.5, 1.25, 9, 6.5 ] );
  ```

  ```text
  -38.44915602
  ```

- **Method:** It sums the Poisson log-likelihood terms that depend on the model.

### `cstat`

- **In plain words:** Gives you the C-statistic: how far counts are from a model, with 0 for a perfect fit. You need it for a goodness of fit.

- **Call:** `cstat($counts, $model)` after `use Math::RiceMath::PhysStats qw(cstat);`. Single precision: call `cstat_f32(...)`. Both arguments are array references of the same length.
- **Inputs:** `counts` is a list of whole numbers, each 0 to 1,000,000, at least 1 bin. `model` is the expected count per bin, each 0 to 10,000,000.
- **Result:** Type: a number, 0 or more.
- **Errors:** an input is outside its allowed range, or the lists differ in length (`InvalidInput`), or a bin has `m = 0` with `n` above 0 (`NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(cstat);
  printf "%.10g\n", cstat( [ 3, 0, 12, 5 ], [ 2.5, 1.25, 9, 6.5 ] );
  ```

  ```text
  3.874656435
  ```

- **Method:** It sums `2 m h(n/m - 1)` with `h(x) = (1+x) ln(1+x) - x`, in a stable form.

### `cstat_expected`

- **In plain words:** Gives you the mean and variance of the C-statistic when the counts follow the model. You need it to judge a fit.

- **Call:** `cstat_expected($model)` after `use Math::RiceMath::PhysStats qw(cstat_expected);`. Single precision: call `cstat_expected_f32(...)`. The argument is an array reference.
- **Inputs:** `model` is the list of expected counts, at least 1, each above 0 and at most 900,000.
- **Result:** Type: an array reference of 2 numbers, `[mean, variance]`.
- **Errors:** an input is outside its allowed range (`InvalidInput`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(cstat_expected);
  my $r = cstat_expected( [55] );
  printf "[%s]\n", join q{ }, map { sprintf q{%.10g}, $_ } @{$r};
  ```

  ```text
  [1.003087409 2.012587186]
  ```

- **Method:** It sums the exact Poisson terms for counts within 12 standard deviations of each mean, plus 40.

### `wstat`

- **In plain words:** Gives you the W statistic for on/off counts with a free background. You need it when the background has no model.

- **Call:** `wstat($on_counts, $off_counts, $tau, $model_signal)` after `use Math::RiceMath::PhysStats qw(wstat);`. Single precision: call `wstat_f32(...)`. The lists are array references of the same length. `tau` is a number.
- **Inputs:** `on_counts` and `off_counts` are whole numbers, each 0 to 1,000,000, at least 1 bin. `tau` is finite and above 0. `model_signal` is the expected signal per bin, each 0 or more.
- **Result:** Type: a number, 0 or more.
- **Errors:** an input is outside its allowed range, or the lists differ in length (`InvalidInput`), or a bin gives no value (`NoValue`).
- **Example:**

  ```perl
  use Math::RiceMath::PhysStats qw(wstat);
  printf "%.10g\n", wstat( [ 10, 3, 0, 7 ], [ 20, 4, 5, 0 ], 2, [ 3, 1, 0, 2.5 ] );
  ```

  ```text
  10.02743471
  ```

- **Method:** It sums `onoff_q` over the bins; each background is at its best value.

## Numbers with uncertainty

Plain calls do not change. Every call above keeps its arguments, errors, return values and result bits. This section is for a measured input, a number with a standard deviation.

Give a measured input as a hash reference `{ value => ..., std_dev => ... }` in the place of a number. You can mix records and plain numbers in the argument order of the function. The function keeps its name. A plain number counts as exact. Counts such as `n` stay plain numbers. The Perl module looks for records only after a plain call meets an argument that is not a number.

The function returns a hash reference with `value`, `std_dev` and `gradient`. `gradient` is an array reference with the derivative for each real input, in argument order. A function with several outputs (for example `discovery_p_value`) gives array references in output order. An output that cannot be found is `undef`; `unavailable` maps its index to the reason. If every output is lost, the call dies.

The pair below shows the plain call first and then the call with a measured background:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::PhysStats qw(asimov_discovery_z);

my $plain    = asimov_discovery_z( 10, 100 );
my $measured = asimov_discovery_z( 10, { value => 100, std_dev => 5 } );
printf "z = %.6g, with the background measured: z = %.6g +- %.6g\n",
    $plain, $measured->{value}, $measured->{std_dev};
```

The inputs of one call are independent. The result `std_dev` adds the variances of the inputs and ignores any link between them. The `value` equals the plain result bit for bit. An input with `std_dev` 0 adds no variance.

Use the gradient when two inputs are linked. For a covariance matrix `$cov` of the inputs, the variance is the sum of `g[i] * g[j] * cov[i][j]` over all pairs:

```perl
my $r   = asimov_discovery_z( { value => 10, std_dev => 1 }, { value => 100, std_dev => 5 } );
my $g   = $r->{gradient};
my $cov = [ [ 1, 2.5 ], [ 2.5, 25 ] ];    # variances on the diagonal, linked inputs
my $var = 0;
for my $i ( 0 .. 1 ) { for my $j ( 0 .. 1 ) { $var += $g->[$i] * $g->[$j] * $cov->[$i][$j] } }
printf "correlated std_dev = %.6g\n", sqrt $var;
```

Errors name the reason. A negative, infinite or NaN `std_dev` gives `InvalidInput` with the field `std_dev`. A RiceMath `Uncertain` object is rejected with `InvalidInput`, because its correlation would be lost: pass records and use the gradient. A two-standard-deviation interval that leaves the range of an input, or comes near a point where the formula changes, gives a warning from `carp` that starts with `near_limit` and names the input; the result is complete. Measured forms exist for every function except `discovery_count` and `fc_acceptance`, which return counts. The `_f32` forms accept records too.

## Errors

A call that the C library refuses throws an exception object. The class of the object tells the kind of error. All classes are below `Math::RiceMath::PhysStats::Error`:

- `...::Error::InvalidInput`: an argument is outside its limits.
- `...::Error::NoValue`: the arguments are valid but have no usable result.
- `...::Error::NullPointer` and `...::Error::Panic`: an internal fault of the C library. You should not see them.
- `...::Error::UnknownError`: a status that the module does not know.
- `...::Error::LibraryNotFound`: the C library is not at the path. The reason names the path that you set and the default path.

The object turns into its message when you print it. These methods give the fields:

- `status`: the code of the C library. It is the kind plus 256 times the position of the argument.
- `kind` and `kind_name`: the kind as a number and as a name, for example `invalid_input`.
- `field` and `reason`: the name of the bad argument and the cause.
- `position`: the place of the bad argument, counted from 1. It is `undef` when no argument is named.
- `expected`, `found`, `index`, `expected_value` and `found_value`: extra numbers. They are `undef` unless the C library sets them. The library gives only text today.

A wrong number of arguments is not an exception object. It is a plain text message.

To catch an error, use `eval`. Save `$@` at once, because the next statement can change it. Then test `ref` and `isa`, as the second program in the Quick start shows.

## Number types

- Each name without an ending uses C `double` (Rust `f64`). The `_f32` form rounds each number argument to C `float` and returns the result widened to a Perl number.
- A count (`n`, `n_on`, `n_off`) is a C `uint32` in both forms. Give a whole number from 0 to 1,000,000. The module does not check a Perl value before it converts it.
- A mean is a number up to 10,000,000. A confidence level is a number above 0 and below 1.
- A result is a number, an integer count, an array reference or a hash reference. The section of each function names its result.

```perl
use Math::RiceMath::PhysStats qw(normal_sf normal_sf_f32);
printf "%.15g\n%.15g\n", normal_sf(1.96), normal_sf_f32(1.96);
```

```text
0.0249978951482204
0.0249978918582201
```

## Accuracy

The module returns the numbers of the C library without change. The C library comes from the Rust library, and the tests compare each of its results with the Rust result and with a high-precision reference. The Perl tests replay every test row through the module and compare the values, the codes and the error details with the Rust results. The tests do not guarantee the accuracy for every input. The function sections of the Rust library give the limits of each function. The single-precision forms have less precision, about 7 decimal digits.

The batch functions `onoff_profile_b_batch` and `batch_kernel` are in the Rust library only.
### count_ratio_interval

**In plain words:** Gives you limits for the ratio of the rates of two counts. You need it for small counts, such as 5 events above and 2 below, where the usual error formula of a ratio is wrong.

**Call:** `count_ratio_interval($a, $b, $exposure_a, $exposure_b, $cl, $method, $prior_a, $prior_b)`; the form `count_ratio_interval_f32` gives single precision.

**Inputs:**
- `a`, `b`: the two counts. Whole numbers; `a + b` is 1 to 1,000,000. Both 0 is an error.
- `exposure_a`, `exposure_b`: the exposure of each count. Finite numbers above 0, in one unit.
- `cl`: the central confidence level, above 0 and below 1. There is no default.
- `method`: 0 for exact, 1 for Wilson, 2 for Bayes (Perl also takes `exact`, `wilson`, `bayes`). `prior_a` and `prior_b` are the Bayes prior parameters, above 0.

**Result:** a hash reference `{lower, upper, kind}`. A limit that does not exist is `undef` and `kind` is `'absent_limit'`; otherwise `kind` is `'ok'`.

**It fails when:** an input is outside its allowed range or is not a finite number (an exception object).

### hardness_ratio_interval

**In plain words:** Gives you limits for the hardness ratio `(Rh - Rs) / (Rh + Rs)` of an X-ray source from its hard and soft counts.

**Call:** `hardness_ratio_interval($hard, $soft, $exposure_hard, $exposure_soft, $cl, $method, $prior_a, $prior_b)`; the form `hardness_ratio_interval_f32` gives single precision.

**Inputs:**
- `hard`, `soft`: the hard and soft counts, as `a` and `b` of `count_ratio_interval`.
- `exposure_hard`, `exposure_soft`, `cl`, `method`, `prior_a`, `prior_b`: as above.

**Result:** a hash reference `{lower, upper, kind}`, from -1 to 1. No hardness limit is absent: when the rate ratio has no upper limit, `upper` is 1 and `kind` is `'ok'`.

**It fails when:** an input is outside its allowed range or is not a finite number (an exception object).

Not in this language: onoff_profile_b_batch, batch_kernel

## More on numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. Without uncertainty nothing changes: the plain calls above stay as they are.

Not in this language: beta_cdf_u, beta_quantile_u, fc_gauss_acceptance_u, fc_gauss_interval_u, fc_gauss_interval_sigma_u, fraction_interval_bayes_u, fraction_median_bayes_u, fraction_interval_exact_u, fraction_interval_wilson_u, onoff_p_bi_u, onoff_z_bi_u

The measured-input forms above are Rust APIs. Their bindings are separate work.

## Release notes

Newest first. These are the changes that a Perl user can see.

- **Released.** Install it with `cpanm Math::RiceMath::PhysStats`. You can also build it from a checkout, as the Install section shows.
- **Unreleased.** This page has a plain-language section for each function.

The full list for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-phys-stats/issues).

## Technical notes

This part is for people who maintain the module.

- `FFI::Platypus` calls the C library without an XS extension and without a second numerical code. The Rust code does all the numerical work through `libm`. The C interface is described in [docs/c-api.md](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/c-api.md).
- The module builds each function from one table in `perl/lib/Math/RiceMath/PhysStats.pm`. The C name is `rm_physstats_<name>` or `rm_physstats_<name>_f32`. The C function writes its result through an output pointer and its error detail into a record. The module turns a non-zero status into an exception object.
- `gate` checks: `perl -c`, `podchecker`, `perlcritic` at severity 3 with `perl/.perlcriticrc`, and `perltidy` with `perl/.perltidyrc`. A lint exception uses `## no critic (Policy::Name) -- reason`.
- The tests run with `prove -I perl/lib -r perl/t`. They need `RICEMATH_PHYS_STATS_LIB` and `RICEMATH_PHYS_STATS_RESULTS` (the file `target/perl/fixture_results.tsv`, made by the gate).
- `t/10-replay.t` replays every generated test row. `t/20-docs.t` runs the example, compares each output line with the marked block, and checks that every export has a row in the function table. `t/22-pages.t` runs every Perl block of this page that has a text block after it, and compares the printed output with that text block. `t/21-dist.t` builds the distribution in a temporary folder and checks its content.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

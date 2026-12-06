# Perl interface

## Status

`Math::RiceMath::PhysStats` in `perl/` is an unpublished Perl 5.20 or later
distribution. It is not on CPAN. All 30 numerical functions have double-precision
and single-precision entry points. The distribution contains the Perl wrapper,
not the native library; use the wrapper and library from the same checkout.

## Why this route

FFI::Platypus 2.00 or later calls the existing C library without an XS extension
or a second numerical implementation. It is the only runtime dependency beyond
Perl's core modules. The Rust core performs all numerical work through `libm`.
See [the C API](c-api.md) for ABI details and [the specs](../spec/) for domains
and accuracy. Development tests use Test2::V0.

## Setup

Install FFI::Platypus and, for tests, Test2::V0 in your Perl environment.
From the checkout root, build the shared library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-phys-stats-capi
perl -Iperl/lib perl/examples/example.pl
```

By default the loader searches this checkout's `target/release/` for
`libricemath_phys_stats_capi.so` (`.dylib` on macOS). To select a library
explicitly, set `RICEMATH_PHYS_STATS_LIB` before the first numerical call:

```sh
RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" \
  perl -Iperl/lib perl/examples/example.pl
```

Relative paths resolve from the current working directory. An installed
wrapper needs an explicit path to the separately built shared library.
`-Iperl/lib` makes the checkout wrapper importable; it does not select the native
library. Loading the Perl module alone does not load the shared library.
To install the wrapper locally, run `perl Makefile.PL`, `make`, `make test`, and
`make install` from `perl/`, with a suitable library path set for tests.
The repository documentation test also needs `docs/perl.md` beside `perl/`;
run the full suite from the checkout as shown below.

## API

Nothing is exported by default. Import selected names with
`use Math::RiceMath::PhysStats qw(normal_sf poisson_pmf);`, or use fully
qualified names. All arguments are positional; wrong arity throws a text error.
`$Math::RiceMath::PhysStats::VERSION` gives the wrapper version.

Unsuffixed names pass floating inputs and outputs as C `double` (Rust `f64`).
The `_f32` twins round floating arguments to C `float` (Rust `f32`) and return
those results widened to Perl numbers. Counts `n`, `n_on`, and `n_off` use
`uint32` for either precision. Supply integral counts in the core domain
(0 through 1,000,000); the FFI layer does not validate Perl values before
conversion. Means are bounded by 10,000,000, and confidence levels are in
`(0, 1)`; further restrictions are specified per function in [the specs](../spec/).
Use a Perl build with double-precision numbers for the f64 interface.

Each table row names one export, its argument order, and its result. Brackets
mean an array reference; braces mean a hash reference. Every other result is a
number. Arrays remain references even in list context.

| Function | Arguments | Result |
|---|---|---|
| `asimov_discovery_z` | `s b` | number |
| `asimov_discovery_z_f32` | `s b` | number |
| `asimov_discovery_z_unc` | `s b sigma_b` | number |
| `asimov_discovery_z_unc_f32` | `s b sigma_b` | number |
| `asimov_exclusion_z` | `s b` | number |
| `asimov_exclusion_z_f32` | `s b` | number |
| `normal_sf` | `z` | number |
| `normal_sf_f32` | `z` | number |
| `normal_cdf` | `z` | number |
| `normal_cdf_f32` | `z` | number |
| `z_from_p` | `p` | number |
| `z_from_p_f32` | `p` | number |
| `p_value_from_q` | `q` | `{ p => probability, z => significance }` |
| `p_value_from_q_f32` | `q` | `{ p => probability, z => significance }` |
| `p_value_q_tilde` | `q mu_over_sigma` | `{ p => probability, z => significance }` |
| `p_value_q_tilde_f32` | `q mu_over_sigma` | `{ p => probability, z => significance }` |
| `cls_from_q` | `q q_asimov` | number |
| `cls_from_q_f32` | `q q_asimov` | number |
| `expected_cls_limit` | `sigma cl n_sigma` | number |
| `expected_cls_limit_f32` | `sigma cl n_sigma` | number |
| `gross_vitells_p_global` | `q n_ref q_ref` | number |
| `gross_vitells_p_global_f32` | `q n_ref q_ref` | number |
| `trials_factor` | `q n_ref q_ref` | number |
| `trials_factor_f32` | `q n_ref q_ref` | number |
| `sidak_p_global` | `p_local trials` | number |
| `sidak_p_global_f32` | `p_local trials` | number |
| `li_ma_z` | `n_on n_off alpha` | number |
| `li_ma_z_f32` | `n_on n_off alpha` | number |
| `onoff_profile_b` | `n_on n_off tau s` | number |
| `onoff_profile_b_f32` | `n_on n_off tau s` | number |
| `onoff_q` | `n_on n_off tau s` | number |
| `onoff_q_f32` | `n_on n_off tau s` | number |
| `poisson_pmf` | `n mu` | number |
| `poisson_pmf_f32` | `n mu` | number |
| `poisson_cdf` | `n mu` | number |
| `poisson_cdf_f32` | `n mu` | number |
| `poisson_sf` | `n mu` | number |
| `poisson_sf_f32` | `n mu` | number |
| `cls_values` | `n s b` | `[CLs+b, CLb, CLs]` |
| `cls_values_f32` | `n s b` | `[CLs+b, CLb, CLs]` |
| `cls_upper_limit` | `n b cl` | number |
| `cls_upper_limit_f32` | `n b cl` | number |
| `cls_expected_limits` | `b cl` | `[minus_2_sigma, minus_1_sigma, median, plus_1_sigma, plus_2_sigma]` |
| `cls_expected_limits_f32` | `b cl` | `[minus_2_sigma, minus_1_sigma, median, plus_1_sigma, plus_2_sigma]` |
| `discovery_p_value` | `n b` | `[p, z]` |
| `discovery_p_value_f32` | `n b` | `[p, z]` |
| `lr_discovery_z` | `n b` | number |
| `lr_discovery_z_f32` | `n b` | number |
| `discovery_count` | `b z` | integer count |
| `discovery_count_f32` | `b z` | integer count |
| `fc_acceptance` | `mu b cl` | `[lower_count, upper_count]` (inclusive) |
| `fc_acceptance_f32` | `mu b cl` | `[lower_count, upper_count]` (inclusive) |
| `fc_interval` | `n b cl step mu_max` | `[lower_mean, upper_mean]` (grid endpoints) |
| `fc_interval_f32` | `n b cl step mu_max` | `[lower_mean, upper_mean]` (grid endpoints) |
| `upper_limit` | `n cl` | number |
| `upper_limit_f32` | `n cl` | number |
| `lower_limit` | `n cl` | number |
| `lower_limit_f32` | `n cl` | number |
| `central_interval` | `n cl` | `[lower_mean, upper_mean]` |
| `central_interval_f32` | `n cl` | `[lower_mean, upper_mean]` |

`poisson_cdf(n, mu)` includes `n`; `poisson_sf(n, mu)` means `P(N >= n)`.
`discovery_p_value(n, b)` uses `P(N >= n)`. The two asymptotic p-value
functions return hash references, whereas the counting p-value returns an
array reference. Expected CLs bands are ordered from -2 to +2 standard deviations.
`fc_interval` scans the caller's `step` and `mu_max` grid; its result is a grid
interval, not an interpolated limit.

## Errors

Catch numerical errors with `eval`, save `$@` immediately, then check `ref` and
`->isa('Math::RiceMath::PhysStats::Error::InvalidInput')` as in the example.
All structured errors inherit `Math::RiceMath::PhysStats::Error` and stringify
to a message. Subclasses are `InvalidInput`, `NoValue`, `NullPointer`, `Panic`,
`UnknownError`, and `LibraryNotFound`, under that namespace.

Accessors `status`, `kind`, `kind_name`, `field`, `reason`, and `position`
expose the C status and detail. `position` is zero-based or `undef` when no
argument is associated. Optional number accessors `expected`, `found`, `index`,
`expected_value`, and `found_value` are `undef` unless their C detail mask bit
was set. The current core supplies text only. A missing library throws
`LibraryNotFound` with a reason naming both the configured path and default;
it has no C status. Wrong arity is a text exception, not a structured C error.
Check the exception class before using its fields.

## Lint and tests

From the checkout root, `nice -n 10 tools/gate.sh` runs syntax checks (`perl -c`),
POD checks (`podchecker`), perlcritic at severity 3 with `perl/.perlcriticrc`,
and perltidy with `perl/.perltidyrc` (no formatting changes allowed).
Lint exceptions use `## no critic (Policy::Name) -- reason` on the smallest
applicable scope; use a concrete policy name and explanation.

The gate builds the C library and emits a native Rust reference stream at
`target/perl/fixture_results.tsv`, then runs:

```sh
RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" \
RICEMATH_PHYS_STATS_RESULTS="$PWD/target/perl/fixture_results.tsv" \
  prove -I perl/lib -r perl/t
```

The existing replay tests compare values, codes and details against native Rust
results for every generated fixture. `t/20-docs.t` runs the example, compares
each output line with the marked block below, checks the script against the
Perl block, and checks that every export appears in the API table.
`t/21-dist.t` copies manifest entries into a temporary directory outside the
checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`, and checks
the tarball's contents. It cleans up the temporary directory and leaves no
build products in `perl/`. It skips with a reason if `make` is absent.

## Example

Run [the script](../perl/examples/example.pl) with the setup command above.
It makes five typical calls and catches a deliberate zero-background error.
The source and output below are checked by the documentation test.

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

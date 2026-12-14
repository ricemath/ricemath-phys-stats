# Math::RiceMath::PhysStats

Calculate counting statistics for physics experiments.
Get Poisson probabilities, significances, confidence limits, and CLs values.
The module calls the RiceMath C library through FFI::Platypus.
It needs Perl 5.20 or later.

Get a prebuilt C archive for your platform from
[the releases page](https://github.com/ricemath/ricemath-phys-stats/releases).
Extract the archive.
Set `RICEMATH_PHYSSTATS_LIB` to the full path of the shared library.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.

Install the Perl module when it is available on CPAN:

```sh
cpanm Math::RiceMath::PhysStats
```

Run this example after you set the library path:

```perl
use strict;
use warnings;
use Math::RiceMath::PhysStats qw(normal_sf poisson_pmf);
printf "Normal upper tail: %.6g\n", normal_sf(3);
printf "Poisson probability: %.6g\n", poisson_pmf(10, 3.2);
```

The loader also checks optional Alien::RiceMath, installed share folders,
optional FFI::CheckLib, system library paths, and a checkout build.
These optional modules are not required dependencies.

Read [the Perl guide](https://github.com/ricemath/ricemath-phys-stats/blob/HEAD/docs/perl.md)
for the full API.

Copyright 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0.

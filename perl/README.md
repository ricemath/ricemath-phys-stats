# Math::RiceMath::PhysStats

Calculate counting statistics with the RiceMath C library through FFI::Platypus.
Functions include Poisson probabilities, Gaussian tails, significances, and confidence limits.
Perl 5.20 or later is required.

Install the Perl module with `cpanm Math::RiceMath::PhysStats`.
Get a [prebuilt C archive](https://github.com/ricemath/ricemath-phys-stats/releases).
Set `RICEMATH_PHYSSTATS_LIB` to the full path of its `.so`, `.dylib`, or `.dll` file.
The loader also checks optional Alien::RiceMath, installed share folders, and system paths.

```perl
use strict;
use warnings;
use Math::RiceMath::PhysStats qw(normal_sf poisson_pmf);
printf "normal_sf(3) = %.15g\n", normal_sf(3);
printf "poisson_pmf(10, 3.2) = %.15g\n", poisson_pmf(10, 3.2);
```

See the [Perl guide](https://github.com/ricemath/ricemath-phys-stats/blob/HEAD/docs/perl.md).
Licensed under MIT OR Apache-2.0. See `LICENSE`.

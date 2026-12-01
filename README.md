# ricemath-phys-stats

Statistics of counting experiments in physics, in Rust, for `f32` and `f64`: Poisson probabilities with
stable forms and Gaussian tails; the p-value and the significance of an observed count over a known
background; Asimov significances with and without a background uncertainty; classical Poisson limits; the
`CLs` method; Feldman-Cousins intervals for a Poisson count with background; the on/off problem (Li-Ma and
the profile likelihood); asymptotic p-values of profile-likelihood test statistics; and the look-elsewhere
effect (Gross-Vitells, Sidak). `no_std`, no allocation, no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (the `Float` trait, the error type, a private bracketing
solver), the Gaussian tails, the Poisson probabilities and the classical limits, the oracle fixtures of
every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits of its stated operations and a second,
independent mpmath route (incomplete gamma functions, quadrature, sorted sums), against `scipy.stats` in
float64, and by properties. Each tolerance comes from a float model of the stated operation order
(`PLAN.md`, design point P4). There is no comparison with pyhf, ROOT or another statistics package.

```rust
use ricemath_phys_stats::{poisson_sf, upper_limit, z_from_p};

// 10 events seen over a known background of 3.2.
let p = poisson_sf(10, 3.2_f64).unwrap(); // P(N >= 10)
let z = z_from_p(p).unwrap(); // about 2.92 sigma
assert!(z > 2.9 && z < 3.0);
// The classical 90 % upper limit on the mean when no event is seen: ln 10.
let up = upper_limit(0, 0.9_f64).unwrap();
assert!((up - 2.302_585_092_994_046).abs() < 1e-14);
```

Conventions: a p-value `p` and a significance `Z` are linked one-sided, `p = 1 - Phi(Z)`; a confidence
level is a number in `(0, 1)`; counts are `u32` up to `10^6`, Poisson means up to `10^7`. The functions
are unit-free (counts and expected counts).

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

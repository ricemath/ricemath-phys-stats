# Compute Feldman-Cousins Poisson intervals

Compute a Feldman-Cousins unified confidence interval for a Poisson signal mean in expected events with known background, or accepted integer counts for a proposed mean. Run the example as a function body returning `Result<(), Error>`.

## Compute a signal interval on a grid

```rust
use ricemath_phys_stats::{Error, fc_acceptance, fc_interval};

let n = 3; // Observed events.
let b = 1.0_f64; // Expected background events.
let cl = 0.9; // Fractional confidence level.
let step = 0.1; // Grid spacing in expected signal events.
let mu_max = 15.0; // Grid end in expected signal events.
let [lo, hi] = fc_interval(n, b, cl, step, mu_max)?;
let [n_low, n_high] = fc_acceptance(hi, b, cl)?;
assert!(lo <= hi && hi < mu_max);
assert!(n_low <= n && n <= n_high);
Ok::<(), Error>(())
```

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` for `fc_interval` | Observed events | `u32`, `[0, MAX_COUNT = 1_000_000]` | `InvalidInput` |
| `mu`, `b` | Expected signal, background events | Finite, nonnegative; each scanned `mu + b <= MAX_MEAN = 10_000_000` | `InvalidInput` |
| `cl` | Dimensionless fraction | Finite, `(0, 1)` | `InvalidInput` |
| `step` | Expected signal events | Finite, positive; `mu_max / step <= MAX_COUNT` | `InvalidInput` |
| `mu_max` | Expected signal events | Finite, nonnegative | `InvalidInput` |

`fc_acceptance` returns inclusive integer count endpoints. `fc_interval` returns signal-mean grid endpoints. See the [spec](../../spec/fc_poisson.yaml) and [rustdoc](../../src/fc_poisson.rs).

## Handle errors

`fc_interval` returns `NoValue` if no grid point accepts the observation or the last accepted point reaches the grid end. Increase `mu_max` within the domain for a truncated interval; do not report that grid end as a bound.

## Accuracy on validated inputs ([report](../validation-report.json))

The [validation report](../validation-report.json) gives worst errors for each function and float type in `eps * scale` units, not universal bounds. Each fixture uses its own `k * eps * scale` bound; see [PLAN](../../PLAN.md). Fixture endpoints are exact or allow one count or grid step near ranking ties; this is not a grid-resolution guarantee.

## Pitfalls with ordering and grid resolution

- Feldman-Cousins ranks counts by `P(n; mu + b) / P(n; max(n, b))`, adding the higher-ranked neighbor until coverage reaches `cl`. Ties take the lower count.
- Give the observed count and known background separately; do not subtract background from `n`.
- The returned endpoints lie on `k * step`. Choose the spacing for your use and check a finer grid before interpreting endpoint precision.
- Zero signal and zero background give the acceptance interval `[0, 0]`. A smaller step may require a larger allowed grid count; `mu_max / step` remains bounded.
- Prefer `f64` when decisions near ranking ties matter; `f32` may choose a neighboring count or grid point.

## Related tasks and functions

[CLs signal limits](cls-signal-limits-and-expected-bands.md); [Garwood intervals](poisson-probabilities-and-confidence-limits.md); [Choose a function](index.md#which-function-do-i-need).

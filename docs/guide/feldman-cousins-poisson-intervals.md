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
println!("Signal interval=[{lo}, {hi}] events on a grid of step {step}");
println!("Accepted counts at the upper endpoint=[{n_low}, {n_high}]");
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

Propagate `Error` with `?`, or display it to identify the first invalid argument.
`fc_interval` returns `NoValue` if no grid point accepts the observation or the last accepted point reaches the grid end. Increase `mu_max` within the domain for a truncated interval; do not report that grid end as a bound.

## Accuracy on validated inputs ([report](../validation-report.json))

| Function | f64 | f32 |
|---|---|---|
| `fc_acceptance` | 0.000e0 | 0.000e0 |
| `fc_interval` | 0.000e0 | 1.922e2 |

Table values are worst errors in `eps * scale` units, not a grid-resolution guarantee. The fixtures require exact endpoints or allow one count or one grid step near ranking ties. These are fixture results, not universal bounds; [PLAN](../../PLAN.md) and the [spec](../../spec/fc_poisson.yaml) describe the decision checks.

## Pitfalls with ordering and grid resolution

- Feldman-Cousins ranks counts by `P(n; mu + b) / P(n; max(n, b))`, adding the higher-ranked neighbor until coverage reaches `cl`. Ties take the lower count.
- Give the observed count and known background separately; do not subtract background from `n`.
- The returned endpoints lie on `k * step`. Choose the spacing for your use and check a finer grid before interpreting endpoint precision.
- Zero signal and zero background give the acceptance interval `[0, 0]`. A smaller step may require a larger allowed grid count; `mu_max / step` remains bounded.
- Prefer `f64` when decisions near ranking ties matter; `f32` may choose a neighboring count or grid point.

## Related tasks and functions

- [CLs signal limits](cls-signal-limits-and-expected-bands.md) provides `cls_upper_limit` with known background.
- [Garwood intervals](poisson-probabilities-and-confidence-limits.md) uses `central_interval` without background subtraction.
- [Choose a function](index.md#which-function-do-i-need).

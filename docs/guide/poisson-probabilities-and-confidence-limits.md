# Compute Poisson probabilities and Garwood confidence limits

Compute Poisson event probabilities and classical Neyman confidence limits, including the central Garwood interval, for a mean in expected events (dimensionless counts).

## Compute probabilities and a confidence interval

This block is a function body returning `Result<(), Error>`; [its test](../../tests/doc_examples.rs) runs it as `poisson_probabilities_and_confidence_limits_block_1`.

```rust
use ricemath_phys_stats::{Error, central_interval, lower_limit, poisson_cdf};
use ricemath_phys_stats::{poisson_pmf, poisson_sf, upper_limit};

let n = 3; // Observed events.
let mu = 2.0_f64; // Expected events.
let cl = 0.9; // Fractional confidence level.
let pmf = poisson_pmf(n, mu)?;
let cdf = poisson_cdf(n, mu)?;
let sf = poisson_sf(n, mu)?;
let lower = lower_limit(n, cl)?;
let upper = upper_limit(n, cl)?;
let [lo, hi] = central_interval(n, cl)?;
println!("P(N=n)={pmf}, P(N<=n)={cdf}, P(N>=n)={sf}");
println!("One-sided bounds: {lower}, {upper}; central: [{lo}, {hi}] expected events");
assert!(pmf > 0.0 && pmf <= cdf && pmf <= sf);
assert!(lo < lower && lower < upper && upper < hi);
Ok::<(), Error>(())
```

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` | Observed events | `u32`, `[0, MAX_COUNT = 1_000_000]` | `InvalidInput` above maximum |
| `mu` for probabilities | Expected events | Finite, `[0, MAX_MEAN = 10_000_000]` | `InvalidInput` |
| `cl` for limits | Dimensionless fraction | Finite, `(0, 1)` | `InvalidInput` |

Domains: [Poisson spec](../../spec/poisson.yaml), [limits spec](../../spec/limits.yaml).
The probability uses the saddle-point form associated with Loader; [rustdoc](../../src/poisson.rs) records the method.

## Handle errors

Propagate errors with `?`, or display `Error` to identify the first invalid argument.
Probabilities may underflow to zero without error. Limits can return `NoValue` if the root search encounters NaN or cannot find a finite upper bracket; report this rather than a numerical bound. See [limits rustdoc](../../src/limits.rs).

## Accuracy on validated inputs

[Validation report](../validation-report.json) worst error in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `poisson_pmf` | 9.156e1 | 3.627e1 |
| `poisson_cdf` | 1.135e2 | 1.929e2 |
| `poisson_sf` | 2.790e2 | 2.429e2 |
| `upper_limit` | 1.897e0 | 1.160e0 |
| `lower_limit` | 1.218e0 | 3.012e0 |
| `central_interval` | 1.548e0 | 1.529e0 |

`eps` is machine epsilon; `scale` is the fixture scale. These fixture maxima are not universal bounds; each row uses `k * eps * scale` ([PLAN](../../PLAN.md)).

## Pitfalls with tails, confidence levels and edge counts

- Both tails include `n`: `CDF(n) + SF(n + 1) = 1`. Supply a fractional confidence level, not a percentage.
- Limits take the observed count without background subtraction. The central interval splits `1 - cl` equally between tails; separate one-sided limits at `cl` differ.
- Zero observations give a zero lower bound. At zero mean, all probability is at zero events.
- Counts through `MAX_COUNT` are exact in `f32`; tiny probabilities can still underflow. [PLAN](../../PLAN.md) excludes results below the smallest normal f32 value from its f32 fixtures.

## Related tasks and functions

- [Observed-count significance](observed-count-significance.md) uses `discovery_p_value` for known background.
- [Function index](../../README.md#find-a-function): `cls_upper_limit` and `fc_interval` provide signal bounds with background.

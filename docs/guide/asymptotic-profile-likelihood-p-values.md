# Convert asymptotic profile-likelihood statistics to p-values

Convert asymptotic profile-likelihood statistics q0, q_mu and boundary-adjusted q-tilde to one-sided p-values and Gaussian significance Z (sigma), or compute CLs and expected signal limits using the forms cited to Cowan, Cranmer, Gross and Vitells. Run the example as a function body returning `Result<(), Error>`.

## Compute p-values, CLs and expected limits

```rust
use ricemath_phys_stats::{Error, cls_from_q, expected_cls_limit};
use ricemath_phys_stats::{p_value_from_q, p_value_q_tilde};

let q = 4.0_f64; // Dimensionless supplied test statistic.
let q_asimov = 4.0; // Same statistic on the Asimov data.
let [p, z] = p_value_from_q(q)?;
let [p_tilde, z_tilde] = p_value_q_tilde(q, 1.0)?; // mu / sigma = 1.
let cls = cls_from_q(q, q_asimov)?;
let sigma = 2.0; // Signal-estimator standard deviation in expected events.
let minus_one = expected_cls_limit(sigma, 0.9, -1.0)?;
let median = expected_cls_limit(sigma, 0.9, 0.0)?;
let plus_one = expected_cls_limit(sigma, 0.9, 1.0)?;
println!("p={p}, Z={z}; boundary p={p_tilde}, Z={z_tilde}; CLs={cls}");
println!("Expected limits: {minus_one}, {median}, {plus_one} events");
assert!(p_tilde < p && z_tilde > z);
assert!(minus_one < median && median < plus_one);
Ok::<(), Error>(())
```

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `q`, `q_asimov` | Dimensionless likelihood-ratio statistic | Finite, nonnegative | `InvalidInput` |
| `mu_over_sigma` | Dimensionless ratio | Finite, positive | `InvalidInput` |
| `sigma` | Units of the signal parameter | Finite, positive | `InvalidInput` |
| `cl` | Dimensionless fraction | Finite, `(0, 1)` | `InvalidInput` |
| `n_sigma` | Gaussian standard deviations | Finite | `InvalidInput` |

Expected limits have the same units as `sigma`; use expected events when the signal parameter is an event mean. Domains and formulas: [spec](../../spec/asymptotic.yaml), [rustdoc](../../src/asymptotic.rs).

## Handle errors

Propagate `Error` with `?`, or display it to identify the first invalid argument.
`NoValue` reports a nonfinite boundary significance or limit, an unusable intermediate p-value, or a CLs denominator below the type's smallest positive normal value. P-value tails may underflow to zero without an error. Use `f64` when `f32` tails are too small.

## Accuracy on validated inputs ([report](../validation-report.json))

| Function | f64 | f32 |
|---|---|---|
| `p_value_from_q` | 7.258e2 | 3.764e0 |
| `p_value_q_tilde` | 2.202e2 | 3.525e1 |
| `cls_from_q` | 5.478e0 | 3.890e0 |
| `expected_cls_limit` | 1.039e1 | 1.384e1 |

Table values are worst errors in `eps * scale` units. `eps` is machine epsilon; `scale` is the fixture scale. These measure numerical evaluation on fixtures, not the validity of the large-sample approximation. Each row uses `k * eps * scale`; see [PLAN](../../PLAN.md).

## Pitfalls with boundaries and asymptotic assumptions

- Supply a likelihood-ratio statistic, not Z. The half-chi-square law gives `Z = sqrt(q)` and `p = Q(Z)`; at zero it gives p equal to one half.
- The formulas assume one parameter of interest and large samples. The crate does not fit a model or check those assumptions.
- For q-tilde, the boundary changes the formula above `(mu / sigma)^2`. Supply `mu / sigma`, not its square.
- Expected bands use `n_sigma = -2, -1, 0, 1, 2`; zero selects the median. Supply a fractional `cl`.

## Related tasks and functions

- [Poisson CLs limits](cls-signal-limits-and-expected-bands.md) computes limits directly from a count.
- [Asimov significance](asimov-discovery-and-exclusion-significance.md) forecasts sensitivity from expected event counts.
- [Choose a function](index.md#which-function-do-i-need).

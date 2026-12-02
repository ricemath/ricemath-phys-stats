# Convert Gaussian p-values and one-sided significances

Convert a one-sided Gaussian p-value to significance Z in standard deviations (sigma), or compute the standard normal upper tail Q(Z) and lower tail Phi(Z).

## Compute a p-value and recover its significance

This block is a function body returning `Result<(), Error>`; [its test](../../tests/doc_examples.rs) runs it as `gaussian_p_values_and_significances_block_1`.

```rust
use ricemath_phys_stats::{Error, normal_cdf, normal_sf, z_from_p};

let z = 5.0_f64; // Gaussian standard deviations; one-sided.
let p = normal_sf(z)?;
let cdf = normal_cdf(z)?;
let recovered_z = z_from_p(p)?;
println!("Z={z} sigma, p={p}, Phi(Z)={cdf}, recovered Z={recovered_z} sigma");
assert!(p > 0.0 && p < 0.5);
assert!(recovered_z > 0.0);
Ok::<(), Error>(())
```

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `z` for `normal_sf`, `normal_cdf` | Standard deviations | Any non-NaN value; infinities allowed | `InvalidInput` for NaN |
| `p` for `z_from_p` | Dimensionless probability | Finite, `[T::MIN_POSITIVE, 1)` | `InvalidInput` |

Here `T` is `f32` or `f64`; `MIN_POSITIVE` is its smallest positive normal value.
Domains and formulas: [normal spec](../../spec/normal.yaml), [rustdoc source](../../src/normal.rs).

## Handle errors

Propagate `Error` with `?`, as above, or display it to identify the invalid argument.
`z_from_p` rejects zero, one and subnormal probabilities. Normal tails at infinite Z return zero or one.
An underflowed tail can be zero without error; check the p-value domain before inverting it.

## Accuracy on validated inputs

[Validation report](../validation-report.json) worst error in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `normal_sf` | 2.430e2 | 8.691e0 |
| `normal_cdf` | 2.430e2 | 6.429e-1 |
| `z_from_p` | 6.954e2 | 4.241e2 |

`eps` is the type's machine epsilon; `scale` is the fixture scale. These are measured maxima on fixture rows, not bounds for all inputs. Each row has its own bound `k * eps * scale`; see [PLAN](../../PLAN.md).

## Pitfalls when choosing a tail or float type

- Use `normal_sf(z)` for an upper tail rather than subtracting `normal_cdf(z)` from one.
- This convention is one-sided: `p = 1 - Phi(Z)`. A p-value above 0.5 gives negative Z.
- `f32` has a higher smallest normal value than `f64`; use `f64` for smaller p-values. A value rounded to one cannot be inverted.

## Related tasks and functions

- [Assess an observed count](observed-count-significance.md) with `discovery_p_value`.
- [Forecast Asimov sensitivity](asimov-discovery-and-exclusion-significance.md) with `asimov_discovery_z`.
- [Function index](../../README.md#find-a-function) for `p_value_from_q` and `p_value_q_tilde`.

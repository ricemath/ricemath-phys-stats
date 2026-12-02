# Test an observed count against a known background

Compute an exact Poisson discovery p-value and its one-sided Gaussian significance Z (sigma), a signed likelihood-ratio significance, or the event count needed for discovery over a known background.

## Compute significance and the discovery threshold

This block is a function body returning `Result<(), Error>`; [its test](../../tests/doc_examples.rs) runs it as `observed_count_significance_block_1`.

```rust
use ricemath_phys_stats::{Error, discovery_count, discovery_p_value};
use ricemath_phys_stats::{lr_discovery_z, normal_sf, poisson_sf};

let n = 10; // Observed events.
let b = 3.2_f64; // Expected background events.
let target_z = 5.0; // One-sided Gaussian standard deviations.
let [p, z] = discovery_p_value(n, b)?;
let lr_z = lr_discovery_z(n, b)?;
let threshold = discovery_count(b, target_z)?;
println!("Exact p={p}, Z={z} sigma; likelihood-ratio Z={lr_z} sigma");
println!("Target Z={target_z} sigma requires {threshold} observed events");
let target_p = normal_sf(target_z)?;
assert!(poisson_sf(threshold, b)? <= target_p);
assert!(poisson_sf(threshold - 1, b)? > target_p);
Ok::<(), Error>(())
```

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` for `discovery_p_value` | Observed events | `u32`, `[1, MAX_COUNT = 1_000_000]` | `InvalidInput` |
| `n` for `lr_discovery_z` | Observed events | `u32`, `[0, MAX_COUNT]` | `InvalidInput` above maximum |
| `b` | Expected background events | Finite, `(0, MAX_MEAN = 10_000_000]` | `InvalidInput` |
| `z` for `discovery_count` | Gaussian standard deviations | Finite, `z > 0` | `InvalidInput` |

Domains and methods: [counting spec](../../spec/counting.yaml), [rustdoc](../../src/counting.rs).

## Handle errors

Propagate `Error` with `?`, or display it to identify the first invalid argument.
`discovery_p_value` returns `NoValue` when its p-value is below the type's smallest positive normal value or rounds to one. Use `f64` for tails too small for `f32`; report unavailable results rather than assigning infinite Z.
`lr_discovery_z` returns `NoValue` for a nonfinite excess ratio or result. `discovery_count` returns `NoValue` when its search would pass `MAX_COUNT`.

## Accuracy on validated inputs

[Validation report](../validation-report.json) worst error in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `discovery_p_value` | 2.850e2 | 1.361e2 |
| `lr_discovery_z` | 9.997e-1 | 9.736e-1 |
| `discovery_count` | 0.000e0 | 0.000e0 |

`eps` is machine epsilon; `scale` is the fixture scale. These are fixture maxima, not universal bounds. Each row uses `k * eps * scale`; the count's fixture tolerance is zero ([spec](../../spec/counting.yaml), [PLAN](../../PLAN.md)).

## Pitfalls with counts, tails and deficits

- The exact upper tail includes `n`. Its Gaussian transform differs from the signed likelihood-ratio root; label which significance you report.
- Zero observations are invalid for `discovery_p_value`; `lr_discovery_z` accepts zero and gives `-sqrt(2 * b)`. Use `poisson_sf` if only that tail is needed.
- Zero background is invalid. A deficit gives negative likelihood-ratio Z. `discovery_count` takes target Z, not target p.
- Counts through `MAX_COUNT` are exact in `f32`, but tails may underflow or round to one. `discovery_count` compares tails in the selected float type.

## Related tasks and functions

- [Poisson probabilities and Garwood limits](poisson-probabilities-and-confidence-limits.md) uses `poisson_sf` for the inclusive tail.
- [Gaussian conversions](gaussian-p-values-and-significances.md) uses `z_from_p` and `normal_sf`.
- [Asimov sensitivity](asimov-discovery-and-exclusion-significance.md) uses `asimov_discovery_z` before data are observed.

# Compute Asimov discovery and exclusion significance

Compute median Asimov discovery or exclusion significance in Gaussian standard deviations (sigma) from expected signal and background event counts, using the forms cited to Cowan, Cranmer, Gross and Vitells.

## Compute median sensitivity with background uncertainty

This block is a function body returning `Result<(), Error>`; [its test](../../tests/doc_examples.rs) runs it as `asimov_discovery_and_exclusion_significance_block_1`.

```rust
use ricemath_phys_stats::asimov_exclusion_z;
use ricemath_phys_stats::{Error, asimov_discovery_z, asimov_discovery_z_unc};

let s = 5.0_f64; // Expected signal events.
let b = 10.0; // Expected background events.
let sigma_b = 1.0; // Absolute background uncertainty in events.
let discovery = asimov_discovery_z(s, b)?;
let uncertain = asimov_discovery_z_unc(s, b, sigma_b)?;
let exclusion = asimov_exclusion_z(s, b)?;
println!("Discovery={discovery} sigma; with uncertainty={uncertain} sigma");
println!("Exclusion={exclusion} sigma");
assert!(discovery > exclusion && exclusion > 0.0);
assert!(uncertain < discovery);
Ok::<(), Error>(())
```

The uncertainty form is cited to Cowan's background-uncertainty note in the [spec](../../spec/asimov.yaml).

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `s` | Expected signal events | Finite, `s >= 0` | `InvalidInput` |
| `b` | Expected background events | Finite, `b > 0` | `InvalidInput` |
| `sigma_b` for `asimov_discovery_z_unc` | Absolute uncertainty in events | Finite, `sigma_b >= 0` | `InvalidInput` |

Counts here are dimensionless expectations and may be fractional. These functions impose no `MAX_MEAN` cap; see [rustdoc](../../src/asimov.rs).

## Handle errors

Use `?` to propagate `Error`, or display it to identify the first invalid argument.
`NoValue` reports overflow of `s / b` or a nonfinite result. Report that failure and check input magnitudes before retrying, rather than treating it as zero sensitivity.

## Accuracy on validated inputs

[Validation report](../validation-report.json) worst error in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `asimov_discovery_z` | 1.814e0 | 1.303e0 |
| `asimov_discovery_z_unc` | 1.799e0 | 3.197e0 |
| `asimov_exclusion_z` | 1.150e0 | 1.037e0 |

`eps` is machine epsilon; `scale` is the fixture scale. These are fixture maxima, not bounds for all inputs. Each row uses `k * eps * scale`; [PLAN](../../PLAN.md) explains the routes.

## Pitfalls with expected counts and uncertainty

- Supply expected signal `s`, not the total observed count. Use absolute `sigma_b`, not its variance or a relative fraction.
- Zero signal gives zero significance; zero background is invalid. Exclusion here assumes known background.
- Zero uncertainty, including a squared uncertainty that underflows, gives the known-background discovery result bit for bit.
- The method uses stable forms for tiny `s / b`; [PLAN](../../PLAN.md) includes `s / b = 1e-12`. In `f32`, small values can underflow and large intermediate values can overflow; choose `f64` when needed.

## Related tasks and functions

- [Observed-count significance](observed-count-significance.md) assesses data with `discovery_p_value`.
- [Gaussian conversions](gaussian-p-values-and-significances.md) uses `normal_sf` to convert Z to p.
- [Function index](../../README.md#find-a-function): `cls_expected_limits` forecasts signal limit bands.

# Worked examples

Use these short programs to answer common questions from a counting experiment.

## Check a high event count

A detector records a 3.0 standard deviation excess. The one-sided chance probability is about 0.001350.

```rust
use ricemath_phys_stats::normal_sf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let p = normal_sf(3.0_f64)?;
    println!("{p:.6}");
    Ok(())
}
```

```python
import pyrmathphysstats as stats

p = stats.normal_sf(3.0)
print(f"{p:.6f}")
```

```text
0.001350
```

This probability helps you judge whether the excess is unusual under the background-only model.

## Compare signal and control counts

An observation has 15 events in the signal region and 40 in the control region. The control-to-signal exposure ratio is 0.25.

```rust
use ricemath_phys_stats::li_ma_z;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let z = li_ma_z(15, 40, 0.25_f64)?;
    println!("{z:.4}");
    Ok(())
}
```

```python
import pyrmathphysstats as stats

z = stats.li_ma_z(15, 40, 0.25)
print(f"{z:.4f}")
```

```text
1.2961
```

This significance summarizes the difference between the signal and control counts.

## Set an upper signal limit

An experiment sees 3 events with an expected background of 2.0 events. A 90% confidence level gives an upper signal limit in expected events.

```rust
use ricemath_phys_stats::cls_upper_limit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let limit = cls_upper_limit(3, 2.0_f64, 0.9)?;
    println!("{limit:.4}");
    Ok(())
}
```

```python
import pyrmathphysstats as stats

limit = stats.cls_upper_limit(3, 2.0, 0.9)
print(f"{limit:.4f}")
```

```text
4.9259
```

This limit is the largest signal mean that remains allowed by the CLs procedure at the chosen confidence level.

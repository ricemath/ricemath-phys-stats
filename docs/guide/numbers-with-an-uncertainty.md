# Numbers with an uncertainty

Use this page when your input is a measured number with an error bar, and you want the error bar of the result too.

## When to use it

Use it when an input, such as an expected count `mu`, is known only to some `std_dev` (a standard deviation). You give the number and its `std_dev`. The call gives back the result and its `std_dev`. Use the plain call when you have no error bar to carry. The two calls give the same result value.

A `std_dev` is one standard deviation, in the unit of its input. It is 0 or more. A `std_dev` of 0 means the input is exact. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its types and its error messages. It is no slower. It needs no new argument and nothing more to install. A program that uses only plain calls does not see the uncertain calls.

## Plain and uncertain side by side

Rust. The blocks need `use ricemath_phys_stats::poisson::{poisson_sf, poisson_sf_u};` and `use ricemath_phys_stats::uncertain::Measured;`. The plain call comes first. The uncertain call uses the same name with `_u`, and takes one `Measured` for each real input, in the same order. The count `n` stays a plain integer.

The type `Measured` (and `Uncertain`, `Warning`, `Unavailable`, `Field`) is shared by the ricemath libraries: it comes from `ricemath-core`, so one measured value goes into a `_u` function of any of them with no conversion.

```rust
let p = poisson_sf(10, 3.2_f64).unwrap();
println!("p = {p:.6}");
```

```text
p = 0.001762
```

```rust
let mu = Measured::new(3.2_f64, 0.3).unwrap();
let r = poisson_sf_u(10, mu).unwrap();
println!("p = {:.6} +/- {:.6}", r.value, r.std_dev);
```

```text
p = 0.001762 +/- 0.001186
```

The value of the uncertain result has the same bits as the plain result.

The same call in other languages (the `std_dev` is the second number of each pair):

```python
p = poisson_sf(10, 3.2)                      # plain
r = poisson_sf(10, Uncertain(3.2, 0.3))      # uncertain
```

```go
p, err := PoissonSf(10, 3.2)                       // plain
r, err := PoissonSfU(10, Measured[float64]{3.2, 0.3}) // uncertain
```

```java
double p = PhysStats.poissonSf(10, 3.2);                          // plain
UncertainResult r = PhysStats.poissonSf(10, new Measured(3.2, 0.3)); // uncertain
```

```csharp
double p = PhysStats.PoissonSf(10, 3.2);                             // plain
UncertainResult r = PhysStats.PoissonSf(10, new Measured(3.2, 0.3)); // uncertain
```

For JavaScript, Perl and MATLAB, the inputs count as independent. Each input has its own `std_dev`, and no correlation can be given.

## A warning

If an input plus or minus 2 standard deviations leaves its valid range, you get the full result and a warning that names the input. The warning is `near_limit`. It is not a failure and it is never silent. An input value that is itself outside the range is an error, as in the plain call.

```rust
let mu = Measured::new(0.1_f64, 0.1).unwrap();
let r = poisson_sf_u(1, mu).unwrap();
if let Some(w) = r.warning {
    println!("warning: {w}");
}
```

```text
warning: near_limit: mu
```

Near a corner, where the formula of the function changes, the larger `+/-` is given with the same warning.

## An output that is unavailable

At a jump, where the result changes by more than its error bar can describe, a `+/-` would be wrong, so that output is unavailable. You get the reason instead of a number. The other outputs of the same call are normal. A function with one output gives an error. To go on, move the input away from the jump, or use the plain call and judge the error bar yourself.

## Correlated inputs

By default the inputs are independent. When two inputs are linked, give the correlation matrix to the `_propagate` form of the function. It returns the gradient too. The variance of the result is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`, where `g` is the slope, `u` the `std_dev` and `r` the correlation matrix.

## The method is first order

The `std_dev` of the result comes from the slope of the function at the input value. It is exact for a straight line and is a good guide when the `std_dev` is small compared with the scale on which the function bends. For a large `std_dev`, check with plain calls at the ends of the range.

## Related

- [Choose a statistics function](index.md)
- [All functions](../pages/functions.md)

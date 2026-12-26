# Methods of src/fraction.rs

Notation: `k` successes in `n` trials, `1 <= n <= 1e6`; `alpha = 1 - cl`. `Beta(a, b)` quantile `Q_B(p; a, b)`
is `beta_quantile`.

## fraction_interval_bayes

What it calculates: the equal-tail credible interval of the fraction with a Beta prior.

Equation: the posterior is `Beta(k + prior_a, n - k + prior_b)`; the interval is `[Q_B(alpha/2), Q_B(1 - alpha/2)]`.

Steps: check `k <= n`, `cl`, priors in (0, 1e6]; compute the two quantiles; clip to [0, 1] and order.
Source: Cameron (2011), Eq. 2, 3 and Section 3 (read directly, as the specification records).

## fraction_median_bayes

What it calculates: the posterior median `Q_B(1/2; k + prior_a, n - k + prior_b)`. Steps and source as above.

## fraction_interval_exact

What it calculates: the Clopper-Pearson interval.

Equation: `low = Q_B(alpha/2; k, n - k + 1)`, `high = Q_B(1 - alpha/2; k + 1, n - k)`. Edges: `k = 0` gives
`low = 0`, `high = 1 - (alpha/2)^(1/n)`; `k = n` gives `low = (alpha/2)^(1/n)`, `high = 1`.

Steps: as in the equation, with the edge cases by `exp` and `exp_m1` of `ln(alpha/2)/n`. Source: Cameron
(2011), Eq. 5 to 8 (read directly, as the specification records).

## fraction_interval_wilson

What it calculates: the Wilson score interval.

Equation: with `z = Q^-1(alpha/2)`, `p_hat = k / n`: the roots of `(p_hat - p)^2 = z^2 p (1 - p) / n`.

Derivation: expand to `(1 + z^2/n) p^2 - (2 p_hat + z^2/n) p + p_hat^2 = 0`. Multiply by `n`: `(n + z^2) p^2 -
(2 k + z^2) p + k^2 / n = 0`. The roots are `p = [ (k + z^2/2) +- sqrt( (k + z^2/2)^2 - (n + z^2) k^2 / n ) ] / (n + z^2)`.
The term under the root is `k^2 + k z^2 + z^4/4 - k^2 - z^2 k^2/n = z^2 (k (n - k) / n + z^2/4)`. So
`p = [ k + z^2/2 +- z sqrt( k (n - k)/n + z^2/4 ) ] / (n + z^2)`. The product of the roots is `k^2 / (n (n + z^2))`.

Steps: the code takes `high` from the plus sign (1 for `k = n`) and `low = k^2 / (n (n + z^2) high)` from the product
of the roots (0 for `k = 0`), which avoids cancellation. The ends are clipped to [0, 1] and ordered.

# Methods of src/poisson.rs

Notation: `P(n; mu) = mu^n e^-mu / n!`.

## poisson_pmf

Equation: `P(n; mu) = mu^n e^-mu / n!`.

Steps: check `n <= 1e6`, `mu` in [0, 1e7]. `mu = 0` gives 1 for `n = 0` and 0 otherwise; `n = 0` gives `e^-mu`.
Otherwise `exp(-(stirlerr(n) + bd0(n, mu))) / sqrt(2 pi n)`, where `stirlerr(n) = ln n! - (n + 1/2) ln n + n -
ln(sqrt(2 pi))` (from `ln_gamma` for `n <= 15`, else the Stirling series with the terms 1/12, 1/360, 1/1260,
1/1680, 1/1188), and `bd0(n, mu) = n ln(n / mu) + mu - n` (a series in `(n - mu)/(n + mu)` when the two are within 10
percent, at most 1000 terms).

Definition: the equation. The saddle-point form is an exact rewriting of it: `ln P = n ln mu - mu - ln n!` and
`ln n! = (n + 1/2) ln n - n + ln sqrt(2 pi) + stirlerr(n)`, so `ln P = -bd0 - stirlerr - ln sqrt(2 pi n)`. Loader (2000)
describes the form; not read here.

## poisson_cdf

Equation: `P(N <= n; mu) = sum from k = 0 to n of P(k; mu)`.

Steps: `mu <= 0` gives 1. For `n < mu` sum downward from the term `n` using `t_(k-1) = t_k k / mu`, stop when the
term is below `eps` times the sum. Otherwise `1 - upper(n + 1)`, where `upper(m)` sums upward from `P(m; mu)`
with `t_(k+1) = t_k mu / (k + 1)` and the same stop rule.

Definition: the sum.

## poisson_sf

Equation: `P(N >= n; mu) = sum from k = n to infinity of P(k; mu)`; 1 for `n = 0`.

Steps: `mu <= 0` gives 0 for `n >= 1`. For `n > mu` the upward sum `upper(n)`, otherwise `1 - lower(n - 1)`.

Definition: the sum.

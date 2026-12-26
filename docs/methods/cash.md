# Methods of src/cash.rs

Notation: counts `n_i` (integers), model means `m_i`, bins `i = 1..k`; `h(x) = (1 + x) ln(1 + x) - x`.

## cash

What it calculates: the Cash statistic `C = 2 sum_i (m_i - n_i ln m_i)`.

Steps: check equal non-empty lengths, counts at most 1e6, means finite and in range. For each bin: when
`n_i = 0` add `m_i`; when `m_i <= 0` with `n_i > 0` return `NoValue`; otherwise add `m_i - n_i ln m_i`. Return 2 times the sum;
`NoValue` when not finite.

Derivation: the likelihood of independent Poisson counts is `L = prod_i m_i^n_i e^-m_i / n_i!`. Then
`-2 ln L = 2 sum_i (m_i - n_i ln m_i) + 2 sum_i ln n_i!`. The last sum does not depend on the model, so it is
dropped; the rest is `C`. Terms with `n_i = 0` give `m_i` because `0 ln m = 0`.

## cstat

What it calculates: the C statistic (deviance) `2 sum_i m_i h(n_i / m_i - 1)`.

Steps: same checks. A bin with `n_i = 0` and `m_i <= 0` is skipped. A bin term is `2 m_i` for `n_i = 0`;
`NoValue` for `m_i <= 0` with `n_i > 0`; otherwise `2 m_i h((n_i - m_i)/m_i)`. The sum is returned.

Derivation: the saturated model has `m_i = n_i`. The statistic is `-2 ln( L(m) / L(n) )` with the
likelihood of the previous section. `L(m)/L(n) = prod (m_i/n_i)^n_i e^(n_i - m_i)` so
`-2 ln(...) = 2 sum (m_i - n_i + n_i ln(n_i/m_i))`. With `x = n/m - 1`, `m h(x) = n ln(n/m) - n + m`, the same term.
For `n = 0` the term is `2 m`.

## cstat_expected

What it calculates: the mean and the variance of `cstat` for independent Poisson counts with means `m_i`.

Equation: for each bin, `E = sum_n pmf(n; m) t(n, m)` and `Var = sum_n pmf(n; m) (t(n, m) - E)^2` with `t` the
bin term of `cstat`; the results are the sums over bins.

Steps: check `m_i` in (0, 900000]. For each bin sum over the counts `n` from `m - 12 sqrt(m)` to
`m + 12 sqrt(m) + 40` (and `n <= 1e6`), first the mean, then the variance around that mean.

Range and errors: `InvalidInput` for an empty model or a mean out of range; `NoValue` when not finite.

Derivation: the terms of the bins are independent, so the mean and the variance of the sum are the sums of the
mean and the variance of each bin. For one bin with mean `m`, by definition `E = sum_n pmf(n; m) t(n, m)` and
`Var = sum_n pmf(n; m) (t(n, m) - E)^2`. The code stops the sum over `n` at `m + 12 sqrt(m) + 40` (and
at `n <= 1e6`): the omitted terms are the Poisson tail beyond that count, weighted by the bin term `t`, which grows
like `n ln n`; the cut is a choice of the code, with the tail below the tolerance of the code. The test
`cstat_expected_matches_the_defining_sums` compares one bin with the full sum.

## wstat

What it calculates: the W statistic for on/off counts in several bins: the sum of `onoff_q` over bins.

Steps: check that `off_counts` and `model_signal` have the length of `on_counts` (not empty); add
`onoff_q(n_on_i, n_off_i, tau, s_i)` for each bin; `NoValue` when not finite.

Derivation: the bins are independent, so the joint deviance is the sum of the deviance of each bin; the
section `onoff_q` in docs/methods/onoff.md derives the term of one bin with the background profiled out.

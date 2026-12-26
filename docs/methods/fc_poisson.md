# Methods of src/fc_poisson.rs

Notation: signal mean `mu >= 0`, known background `b`, count `n`; `P(n; m)` the Poisson probability.

## fc_acceptance

What it calculates: the acceptance interval `[n_lo, n_hi]` of counts for `mu` at level `cl`, ordered by
the ratio `R(n) = P(n; mu + b) / P(n; max(n, b))`.

Steps: check `mu`, `b`, `mu + b` in the mean range and `cl` in (0, 1). Let `mean = mu + b` (`[0, 0]` for mean 0).
Start at the integer of the larger `R` among `floor(mean)` and `floor(mean) + 1`. Keep `left` and `right`
ends and the sum of `P`. While the sum is below `cl`, take the next count on the left when `R(left - 1) >=
R(right + 1)` (and `left > 0`), otherwise on the right; add its probability.

Source: Feldman and Cousins (1998) give the ordering; not read here. Gap.

## fc_interval

What it calculates: the interval of `mu` for an observed `n`.

Steps: check `n`, `b`, `cl`, `step > 0`, `mu_max >= 0` and `mu_max / step <= 1e6`. Walk the grid `mu_k = k step`
up to `mu_max`. The interval runs from the first grid value whose acceptance interval holds `n` to the last
such value. `NoValue` when no grid value accepts `n` or the last accepting value is the last grid point.

Source: Feldman and Cousins (1998), not read. Gap.

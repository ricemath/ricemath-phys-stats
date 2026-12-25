# Count ratio and hardness ratio: derivation

Two Poisson counts `a ~ Poisson(la ea)` and `b ~ Poisson(lb eb)` with exposures `ea`, `eb` and rates
`la`, `lb`. Let `r = la / lb`. Given `a + b = n`, the count `a` is binomial with `n` trials and

    p = la ea / (la ea + lb eb) = r ea / (r ea + eb).

Solve for `r`: `r = (p / (1 - p)) (eb / ea)`. This is increasing in `p`, so limits `[p_low, p_high]`
of `p` give limits of `r`. `p_high = 1` gives no upper limit of `r` (absent, not a large number).

Hardness ratio of the rates `Rh` (hard) and `Rs` (soft): `(Rh - Rs) / (Rh + Rs) = (r - 1) / (r + 1)`,
increasing in `r`. With `ea = eb`, `r = p / (1 - p)` and the hardness ratio is `2 p - 1`. An absent
upper limit of `r` gives the hardness limit 1.

Limits of `p` come from `fraction_interval_exact`, `fraction_interval_wilson` or
`fraction_interval_bayes`. The background is not subtracted: for a source with background use the
on/off functions. The cited works were not read for this row.

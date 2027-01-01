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

## count_ratio_interval

Derivation: conditioning the two Poisson counts on their sum gives the binomial fraction
p. Solving p = r ea / (r ea + eb) yields r = p eb / ((1-p) ea). The map increases
with p; applying it to both fraction limits gives the ratio interval. A fraction of 1
has no finite ratio limit. At fixed counts, confidence and prior, each finite limit v
has exposure slopes -v/ea and v/eb. Independent exposure deviations therefore add in quadrature.

## hardness_ratio_interval

Derivation: substituting the ratio r into h = (r-1)/(r+1) gives dh/dr = 2/(r+1)^2.
The exposure slopes are -(1-h^2)/(2 ea) and (1-h^2)/(2 eb). An absent upper ratio
limit maps to the constant endpoint h=1 with zero exposure deviation.

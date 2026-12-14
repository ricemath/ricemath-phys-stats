# Batch candidate assessment

The public numerical API has 30 functions. Only `onoff_profile_b` meets the
fixed-arithmetic rule for the first batch API. This is a source inspection,
not a speed measurement. No benchmark result is claimed.

The task requires 2 to 5 functions. Its stop route applies when none qualify.
Exactly one qualifies, so the owner must choose how to proceed before the API
and tests are written. The recommendation is to permit that one function.

| Function | Assessment and reason |
|---|---|
| `onoff_profile_b` | Qualifies: fixed arithmetic and one square root, with two stable branches. |
| `normal_sf` | Leave out: its main work is the transcendental `erfc` call. |
| `normal_cdf` | Leave out: its main work is the transcendental `erfc` call. |
| `z_from_p` | Leave out: Newton iteration with an early stop, logarithms, exponentials, and `erfc`. |
| `poisson_pmf` | Leave out: exponential and logarithmic work, with an early-stop series near the mean. |
| `poisson_cdf` | Leave out: tail summation with an early stop and a Poisson mass evaluation. |
| `poisson_sf` | Leave out: tail summation with an early stop and a Poisson mass evaluation. |
| `upper_limit` | Leave out: bracketing and bisection over Poisson tails. |
| `lower_limit` | Leave out: bracketing and bisection over Poisson tails. |
| `central_interval` | Leave out: two root searches over Poisson tails. |
| `asimov_discovery_z` | Leave out: logarithmic helper with an early-stop series. |
| `asimov_discovery_z_unc` | Leave out: logarithms or early-stop series; the zero-uncertainty branch also uses that work. |
| `asimov_exclusion_z` | Leave out: logarithm or early-stop series. |
| `discovery_p_value` | Leave out: Poisson tail summation and iterative Gaussian inversion. |
| `lr_discovery_z` | Leave out: logarithmic helper with an early-stop series for nonzero counts. |
| `discovery_count` | Leave out: doubling and bisection over counts and Poisson tails. |
| `cls_values` | Leave out: two Poisson CDF evaluations with early-stop sums. |
| `cls_upper_limit` | Leave out: root search over Poisson CDF ratios. |
| `cls_expected_limits` | Leave out: quantile count searches and five limit searches. |
| `fc_acceptance` | Leave out: adaptive growth of the count acceptance range. |
| `fc_interval` | Leave out: signal grid scan with an acceptance search at each point. |
| `p_value_from_q` | Leave out: a square root followed by a transcendental `erfc` call. |
| `p_value_q_tilde` | Leave out: fixed arithmetic branches followed by a transcendental `erfc` call. |
| `cls_from_q` | Leave out: two transcendental normal-tail evaluations. |
| `expected_cls_limit` | Leave out: normal CDF and iterative Gaussian inversion. |
| `li_ma_z` | Leave out: two logarithmic helpers with early-stop series. |
| `onoff_q` | Leave out: the fixed background root is followed by logarithmic deviance helpers with early-stop series. |
| `gross_vitells_p_global` | Leave out: normal tail and exponential. |
| `trials_factor` | Leave out: normal tail and exponential through the global bound. |
| `sidak_p_global` | Leave out: logarithm and exponential. |

Special inputs can take shorter paths. They do not make a whole function a
fixed-arithmetic candidate. Replacing an adaptive series with a fixed loop would
change the scalar operation sequence and is outside this task.
